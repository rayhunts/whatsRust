//! Measures NF2 (open a chat) and NF3 (frame time while scrolling) in the real
//! window, then prints the results and quits.
//!
//! cargo run --release --features benchmark -- --benchmark
//!
//! Keep the window visible while it runs: macOS stops drawing hidden windows.

use std::time::{Duration, Instant};

use gpui_kit::profiler::{FrameEvent, FrameTimingCollector, set_trace_enabled};
use gpui_kit::{
    App, AsyncWindowContext, Entity, InputEvent as _, ScrollDelta, ScrollEvent, Window, point, px,
};

use crate::state::open_chat::OpenChat;
use crate::ui::root::Root;

const BIG_CHAT: i64 = 1;
const SMALL_CHATS: i64 = 30;
const OPENS_PER_KIND: i64 = 30;
/// About 13 seconds in each direction at 60 frames a second.
const SCROLL_FRAMES: usize = 800;
/// 240 pixels a frame is a fast flick: about 14,000 pixels a second.
const SCROLL_STEP: f32 = 240.;
const GIVE_UP_AFTER: Duration = Duration::from_secs(20);

/// Why a run stopped early.
type Failure = &'static str;

pub fn start(root: Entity<Root>, window: &Window, cx: &App) {
    window
        .spawn(cx, async move |cx| {
            let outcome = run(&root, cx).await;
            print_report(&outcome);
            let _ = cx.update(|_, cx| cx.quit());
        })
        .detach();
}

struct Report {
    first_open: Duration,
    big_opens: Vec<Duration>,
    small_opens: Vec<Duration>,
    scroll_up: Scroll,
    scroll_down: Scroll,
}

struct Scroll {
    /// Main-thread work per frame, from the display's signal to handing the
    /// finished frame to the GPU. This is what NF3 limits.
    work: Vec<Duration>,
    /// Time between frames reaching the display. Shows any dropped frames.
    intervals: Vec<Duration>,
    pages_loaded: usize,
}

async fn run(root: &Entity<Root>, cx: &mut AsyncWindowContext) -> Result<Report, Failure> {
    set_trace_enabled(true);
    let chat = wait_until_ready(root, cx).await?;
    let first_open = open(&chat, BIG_CHAT, cx).await?;
    let mut big_opens = Vec::new();
    let mut small_opens = Vec::new();
    for turn in 0..OPENS_PER_KIND {
        let small = BIG_CHAT + 1 + turn % SMALL_CHATS;
        small_opens.push(open(&chat, small, cx).await?);
        big_opens.push(open(&chat, BIG_CHAT, cx).await?);
    }
    Ok(Report {
        first_open,
        big_opens,
        small_opens,
        scroll_up: scroll(&chat, SCROLL_STEP, cx).await?,
        scroll_down: scroll(&chat, -SCROLL_STEP, cx).await?,
    })
}

async fn wait_until_ready(
    root: &Entity<Root>,
    cx: &mut AsyncWindowContext,
) -> Result<Entity<OpenChat>, Failure> {
    let started = Instant::now();
    while started.elapsed() < GIVE_UP_AFTER {
        next_frame(cx).await?;
        let chat = cx.update(|_, cx| {
            let workspace = root.read(cx).workspace()?;
            Some(workspace.read(cx).open_chat.clone())
        });
        if let Ok(Some(chat)) = chat {
            return Ok(chat);
        }
    }
    Err("storage did not become ready")
}

/// Opens a chat the way a click does. Returns the time until the first frame
/// that contains its messages was handed to the display.
async fn open(
    chat: &Entity<OpenChat>,
    chat_id: i64,
    cx: &mut AsyncWindowContext,
) -> Result<Duration, Failure> {
    let mut frames = FrameTimingCollector::new();
    let (loaded, loaded_at) = async_channel::bounded(1);
    let started = Instant::now();
    let _subscription = cx
        .update(|_, cx| {
            let subscription = cx.observe(chat, move |chat, cx| {
                if chat.read(cx).messages().len() > 0 {
                    let _ = loaded.try_send(Instant::now());
                }
            });
            chat.update(cx, |chat, cx| chat.open(chat_id, cx));
            subscription
        })
        .map_err(|_| "the window closed")?;

    let mut loaded_time = None;
    let mut has_drawn = false;
    while started.elapsed() < GIVE_UP_AFTER {
        next_frame(cx).await?;
        loaded_time = loaded_time.or_else(|| loaded_at.try_recv().ok());
        let Some(loaded_time) = loaded_time else {
            continue;
        };
        for event in frames.collect_unseen() {
            match event {
                FrameEvent::Draw(draw) => has_drawn |= draw.draw_start >= loaded_time,
                FrameEvent::Present(present) if has_drawn => {
                    return Ok(present.present_end.duration_since(started));
                }
                FrameEvent::Present(_) => {}
            }
        }
    }
    Err("a chat never appeared; was the window hidden?")
}

/// Sends one real scroll event per frame.
async fn scroll(
    chat: &Entity<OpenChat>,
    step: f32,
    cx: &mut AsyncWindowContext,
) -> Result<Scroll, Failure> {
    let mut frames = FrameTimingCollector::new();
    let mut pages_loaded = 0;
    let mut position = None;
    for _ in 0..SCROLL_FRAMES {
        next_frame(cx).await?;
        cx.update(|window, cx| {
            let event = ScrollEvent {
                position: chat.read(cx).list().viewport_bounds().center(),
                delta: ScrollDelta::Pixels(point(px(0.), px(step))),
                ..Default::default()
            };
            window.dispatch_event(event.to_platform_input(), cx);
            let ends = (
                chat.read(cx).messages().oldest(),
                chat.read(cx).messages().newest(),
            );
            if position.replace(ends).is_some_and(|before| before != ends) {
                pages_loaded += 1;
            }
        })
        .map_err(|_| "the window closed")?;
    }

    let mut work = Vec::new();
    let mut intervals = Vec::new();
    let mut last_draw = None;
    let mut last_present = None;
    for event in frames.collect_unseen() {
        match event {
            FrameEvent::Draw(draw) => last_draw = Some(draw),
            FrameEvent::Present(present) => {
                if let Some(draw) = last_draw.take() {
                    let started = draw.work_start().unwrap_or(draw.draw_start);
                    work.push(present.present_start.duration_since(started));
                }
                if let Some(last) = last_present.replace(present.present_end) {
                    intervals.push(present.present_end.duration_since(last));
                }
            }
        }
    }
    if work.len() < SCROLL_FRAMES * 9 / 10 {
        return Err("too few frames were drawn; was the window hidden?");
    }
    Ok(Scroll {
        work,
        intervals,
        pages_loaded,
    })
}

async fn next_frame(cx: &mut AsyncWindowContext) -> Result<(), Failure> {
    let (sender, frame) = async_channel::bounded(1);
    cx.on_next_frame(move |_, _| {
        let _ = sender.try_send(());
    });
    frame.recv().await.map_err(|_| "the window closed")
}

#[expect(clippy::print_stdout, reason = "the report is this mode's output")]
fn print_report(outcome: &Result<Report, Failure>) {
    let report = match outcome {
        Ok(report) => report,
        Err(reason) => {
            println!("Benchmark stopped: {reason}");
            return;
        }
    };
    println!("NF2, open a chat (target: under 100 ms)");
    println!("  first open     {:.1} ms", ms(report.first_open));
    println!("  100,000 msgs   {}", summary(&report.big_opens));
    println!("  200 msgs       {}", summary(&report.small_opens));
    for (name, scroll) in [("older", &report.scroll_up), ("newer", &report.scroll_down)] {
        println!("NF3, scroll to {name} (target: work under 16 ms)");
        println!("  work           {}", summary(&scroll.work));
        println!("  interval       {}", summary(&scroll.intervals));
        let late = scroll.work.iter().filter(|work| ms(**work) >= 16.).count();
        println!(
            "  {late} of {} frames at or over 16 ms; {} page loads",
            scroll.work.len(),
            scroll.pages_loaded
        );
    }
}

fn summary(samples: &[Duration]) -> String {
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    let at = |percent: usize| {
        let index = (sorted.len() * percent / 100).min(sorted.len().saturating_sub(1));
        sorted.get(index).copied().map_or(f64::NAN, ms)
    };
    format!(
        "median {:.1}, p95 {:.1}, p99 {:.1}, worst {:.1} ms",
        at(50),
        at(95),
        at(99),
        at(100)
    )
}

fn ms(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1_000.
}
