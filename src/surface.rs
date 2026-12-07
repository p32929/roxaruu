//! A picture the GPU threw away gets drawn again.
//!
//! macOS answers "occluded" for a window's surface while it's being covered or
//! uncovered, and egui-wgpu then drops that frame and asks for no other: the
//! screen kept its old picture (new terminal output unseen) until a key was
//! pressed. Here a dropped picture asks for another, a moment later, until one
//! gets through; then it stops by itself.
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use eframe::egui;
use egui_wgpu::SurfaceErrorAction;

/// How long after a dropped picture the next try is.
const RETRY: Duration = Duration::from_millis(100);
/// Quiet this long after the last drop: a picture got through.
const SETTLE: Duration = Duration::from_millis(250);
/// Tries in a row before giving up (30 s), so a surface that never comes back
/// (a driver fault) doesn't keep the window drawing for ever.
const MAX_TRIES: u32 = 300;

type Callback = Arc<dyn Fn(&wgpu::CurrentSurfaceTexture) -> SurfaceErrorAction + Send + Sync>;

/// The drops since the last picture that got through.
#[derive(Default)]
pub(crate) struct Drops {
    count: u32,
    first: Option<Instant>,
    last: Option<Instant>,
}

impl Drops {
    /// The picture drawn at `now` was thrown away.
    fn dropped(&mut self, now: Instant) {
        self.count += 1;
        self.first.get_or_insert(now);
        self.last = Some(now);
    }

    /// After a drop, and quiet since: how many and for how long. Resets.
    fn settled(&mut self, now: Instant) -> Option<(u32, Duration)> {
        let (first, last) = (self.first?, self.last?);
        if now.duration_since(last) < SETTLE {
            return None;
        }
        let done = (self.count, last.duration_since(first));
        *self = Self::default();
        Some(done)
    }
}

static DROPS: Mutex<Drops> = Mutex::new(Drops { count: 0, first: None, last: None });
static CTX: OnceLock<egui::Context> = OnceLock::new();

/// Tell it which window's frames to ask for (the callback has no context).
pub(crate) fn set_context(ctx: &egui::Context) {
    let _ = CTX.set(ctx.clone());
}

/// Keeps `action` (egui-wgpu's own answer), and when that's skipping the
/// frame, asks for another soon, unless the window is hidden (it's meant to
/// draw nothing then, saving power).
fn judge(
    drops: &mut Drops,
    now: Instant,
    action: SurfaceErrorAction,
    hidden: bool,
    request: impl FnOnce(Duration),
) -> SurfaceErrorAction {
    if matches!(action, SurfaceErrorAction::SkipFrame) && !hidden {
        drops.dropped(now);
        if drops.count <= MAX_TRIES {
            request(RETRY);
        }
    }
    action
}

/// egui-wgpu's own answers (`default`), plus the retry.
pub(crate) fn on_surface_status(default: Callback) -> Callback {
    Arc::new(move |status| {
        let action = default(status);
        let Some(ctx) = CTX.get() else { return action };
        let hidden = ctx.input(|i| i.viewport().occluded.unwrap_or(false) || i.viewport().minimized.unwrap_or(false));
        let Ok(mut drops) = DROPS.lock() else { return action };
        let action = judge(&mut drops, Instant::now(), action, hidden, |d| ctx.request_repaint_after(d));
        tracing::debug!(?status, hidden, tries = drops.count, "no picture from the surface");
        action
    })
}

/// Each frame: once drawing has gone quiet after drops, say how it went. While
/// drops are pending, one more frame is asked for to see that. Nothing at all
/// when none were dropped.
fn check(drops: &mut Drops, now: Instant, ctx: &egui::Context) {
    if let Some((count, took)) = drops.settled(now) {
        tracing::debug!(count, took_ms = took.as_millis() as u64, "a picture got through after drops");
    } else if drops.count > 0 {
        ctx.request_repaint_after(SETTLE);
    }
}

/// `check` on the real drops.
pub(crate) fn after_frame(ctx: &egui::Context) {
    if let Ok(mut drops) = DROPS.lock() {
        check(&mut drops, Instant::now(), ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn act(name: &str) -> SurfaceErrorAction {
        match name {
            "skip" => SurfaceErrorAction::SkipFrame,
            "reconfigure" => SurfaceErrorAction::Reconfigure,
            _ => SurfaceErrorAction::RecreateSurface,
        }
    }

    fn name(a: &SurfaceErrorAction) -> &'static str {
        match a {
            SurfaceErrorAction::SkipFrame => "skip",
            SurfaceErrorAction::Reconfigure => "reconfigure",
            SurfaceErrorAction::RecreateSurface => "recreate",
        }
    }

    #[test]
    fn a_dropped_picture_asks_for_another_until_one_gets_through() {
        let mut drops = Drops::default();
        let t0 = Instant::now();
        let mut asked = Vec::new();
        // Covered twice (skipped); the default's other answers kept as they are.
        for (i, a) in ["skip", "skip", "reconfigure", "recreate"].into_iter().enumerate() {
            let before = asked.len();
            let got = judge(&mut drops, t0 + RETRY * i as u32, act(a), false, |d| asked.push(d));
            assert_eq!(name(&got), a, "the default's action is kept");
            assert_eq!(asked.len() - before, usize::from(a == "skip"), "{a}: a retry only after a drop");
        }
        assert_eq!(asked, vec![RETRY, RETRY]);
        // A picture got through: no more drops, so no more asks, and it's said once.
        assert!(drops.settled(t0 + RETRY).is_none(), "too soon to tell");
        assert_eq!(drops.settled(t0 + RETRY + SETTLE), Some((2, RETRY)));
        assert!(drops.settled(t0 + RETRY * 10).is_none(), "said once");
    }

    #[test]
    fn a_hidden_window_is_left_alone_and_retries_stop_at_the_limit() {
        let mut drops = Drops::default();
        let mut asked = 0;
        judge(&mut drops, Instant::now(), act("skip"), true, |_| asked += 1);
        assert_eq!((asked, drops.count), (0, 0), "hidden: nothing asked, nothing counted");
        for _ in 0..MAX_TRIES + 5 {
            judge(&mut drops, Instant::now(), act("skip"), false, |_| asked += 1);
        }
        assert_eq!(asked, MAX_TRIES);
    }

    /// Nothing dropped, nothing asked: the check is free when the screen is fine.
    #[test]
    fn no_drops_means_no_repaints() {
        let ctx = egui::Context::default();
        let asked = Arc::new(Mutex::new(0));
        {
            let asked = asked.clone();
            ctx.set_request_repaint_callback(move |_| {
                if let Ok(mut n) = asked.lock() {
                    *n += 1;
                }
            });
        }
        let mut drops = Drops::default();
        for i in 0..100 {
            check(&mut drops, Instant::now() + Duration::from_secs(i), &ctx);
        }
        assert_eq!(*asked.lock().unwrap(), 0);
        // After a drop it asks (once per frame) to see how it went.
        drops.dropped(Instant::now());
        check(&mut drops, Instant::now(), &ctx);
        assert_eq!(*asked.lock().unwrap(), 1);
    }
}
