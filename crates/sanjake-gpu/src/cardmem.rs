//! The card's memory as one budget for the whole layer: what the system
//! allows, what the layer aims to stay under, and what each pool may be
//! asked to give up for it.
//!
//! The system accounts a budget of the card's own memory to the process and
//! does not refuse what goes past it: it moves the excess to the PC's
//! memory, the card then reads it from there, and frames take seconds until
//! the device is removed (two release runs on a card with a budget of
//! 7.1 GB, as a Series S: 11.8 and 13.6 GB in use at the removal). Nothing
//! of the title's sizes itself by the host's card (its budgets are constants
//! by console), so the bound is the layer's to keep. `crate::hostmem` is
//! the account of what each pool holds; this module is what is done with it.
//!
//! **The figures.** The system's budget and use ([`figures`]) are asked once
//! a frame and held: every reader in a frame goes by the same figures, and
//! a copy made on a title thread costs no call into the system. The launch
//! may name a lower budget (`sanjake run --card-budget`, [`ask`]): for a
//! card other programs share, and for a run on a large card that is to
//! behave as a small one.
//!
//! **The target** is the budget less a margin ([`Figures::target`]): the
//! system's budget moves by hundreds of MB while a title runs, and what no
//! pool names (the runtime's and the driver's own) grows with it. The layer
//! aims to keep the use at or under the target.
//!
//! **The classes.** A pool is of one class ([`Class`]), which says what is
//! done with it when the use nears the target, in this order:
//! - a cache is dropped (the kept mip textures, `crate::mips` `Store::trim`;
//!   free space of the layer's heaps);
//! - what can be placed in the PC's memory instead is placed there
//!   ([`try_place`], asked when a copy is made);
//! - the title's own demand is left to the title, which bounds it by its
//!   stream budget: that budget stepped down while the world ran had the
//!   title retry refused loads tens of thousands of times a frame and shed
//!   slowly, so nothing here moves it; the player can ask for coarser
//!   streamed textures (the texture detail, [`ask_texture_drop`]), and the
//!   streaming pressure ([`Pressure`]) thins far textures first while the
//!   pool refuses or the card is past its target, which the title then
//!   streams by its own level choice;
//! - the rest is required and is never refused.
//!
//! What was given up is counted in every build and said with the account's
//! line ([`line`]).

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

use crate::hostmem::Pool;

pub(crate) mod placeline;
mod placement;

/// What may be done with a pool's memory when the use nears the target
/// (module comment), in the order it is done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub(crate) enum Class {
    /// Held to save work, made again from what the title or the layer still
    /// has: dropped first.
    Cache = 0,
    /// On the card for speed, with a variant in the PC's memory.
    Placeable,
    /// What the title streams, bounded by its own stream budget.
    TitleDemand,
    /// What the title's frame cannot do without.
    Required,
}

/// Every class, in [`Class`]'s order, with its name in the line.
pub(crate) const CLASSES: [(Class, &str); 4] = [
    (Class::Cache, "cache"),
    (Class::Placeable, "placeable"),
    (Class::TitleDemand, "the title's streaming"),
    (Class::Required, "required"),
];

/// The class of `pool`'s memory on the card. The streamed textures are two
/// classes in one pool: the kept ones are a cache, counted apart by the
/// caller (`crate::mips::kept_bytes`).
pub(crate) fn class(pool: Pool) -> Class {
    match pool {
        Pool::Streamed | Pool::Geometry => Class::TitleDemand,
        Pool::Copies | Pool::Bind => Class::Placeable,
        Pool::Textures
        | Pool::FedHeap
        | Pool::RayTracing
        | Pool::FrameGen
        | Pool::Sharpen
        | Pool::RayReconstruction
        | Pool::Upload
        | Pool::ReadBack
        | Pool::Diagnostics
        | Pool::AliasPool => Class::Required,
    }
}

/// The budget the launch asked for, in bytes; 0: the system's.
static ASKED: AtomicU64 = AtomicU64::new(0);

/// The launch names a budget of the card's memory (`sanjake run
/// --card-budget`), in bytes: it takes the place of the system's where it
/// is lower. Call before the title runs.
pub fn ask(budget: Option<u64>) {
    ASKED.store(budget.unwrap_or(0), Relaxed);
    if let Some(b) = budget {
        tracing::info!("card memory: budget {} MB (--card-budget); the lower of it and the system's holds", b >> 20);
    }
}

/// The card's memory as the layer goes by it, in bytes.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Figures {
    /// The budget: the system's, or the launch's where that is lower.
    pub(crate) budget: u64,
    /// The system's own budget.
    pub(crate) system: u64,
    /// The card's own memory in use, by the system's count.
    pub(crate) used: u64,
}

impl Figures {
    /// Keep the same margin for idle cache eviction and detail pressure.
    pub(crate) fn target(&self) -> u64 {
        self.budget.saturating_sub((self.budget / 32).max(MARGIN_LEAST))
    }

    /// The free space the streamed textures' heaps are held at while the
    /// use is near the target (`crate::mips` `Store::trim`): what the
    /// textures of the next frames take with no heap made. A sixteenth of
    /// the budget, between [`RESERVE_LEAST`] and [`RESERVE_MOST`].
    pub(crate) fn reserve(&self) -> u64 {
        (self.budget / 16).clamp(RESERVE_LEAST, RESERVE_MOST)
    }
}

/// The least margin between the budget and the target. (A sixteenth of the
/// budget, at least 256 MB, held a 6 GB card at 4.7-4.8 GB of a budget of
/// 5226 MB that never moved, with streamed textures thinned for want of
/// room.)
/// (LarpCity PR #5691.)
const MARGIN_LEAST: u64 = 160 << 20;
/// The bounds of [`Figures::reserve`].
const RESERVE_LEAST: u64 = 256 << 20;
const RESERVE_MOST: u64 = 1 << 30;

/// Bound DXGI polling even when several frames fit in one refresh interval.
const HELD: Duration = Duration::from_millis(16);

/// The last look at the system: the time of it, what it
/// gave, and the bytes of the streamed textures' heaps then.
struct Look {
    at: Option<Instant>,
    figures: Option<Figures>,
    recover_at: Option<Instant>,
    heaps: u64,
    placed: placement::Placement,
}

static LOOK: Mutex<Look> = Mutex::new(Look {
    at: None, figures: None, recover_at: None, heaps: 0, placed: placement::Placement::new(),
});

/// The most recent figures and streamed texture heap bytes, cached for [`HELD`].
fn look() -> (Option<Figures>, u64) {
    let mut l = LOOK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    refresh_look(&mut l);
    (l.figures, l.heaps)
}

// Respect cuts immediately. A brief DXGI rebound must not restart lending.
fn stable_budget(previous: u64, budget: u64, recover_at: &mut Option<Instant>, now: Instant) -> u64 {
    if budget < previous {
        *recover_at = Some(now + Duration::from_secs(3));
    } else if let Some(at) = *recover_at {
        if now < at {
            return previous;
        }
        let next = previous.saturating_add(512 << 20);
        if budget > next {
            *recover_at = Some(now + Duration::from_secs(1));
            return next;
        }
        *recover_at = None;
    }
    budget
}

// Clancy 05b4857: make a simulated smaller card see the same budget
// contractions as the real adapter. Keep the existing recovery hysteresis.
fn followed_budget(asked: u64, system: u64, peak: u64) -> u64 {
    asked.saturating_sub(peak.saturating_sub(system)).max(asked / 2).min(system)
}

fn effective_budget(asked: u64, system: u64) -> u64 {
    static FOLLOW: std::sync::LazyLock<bool> =
        std::sync::LazyLock::new(|| sanjake_core::switch::on("SANJAKE_CARD_BUDGET_FOLLOW"));
    static PEAK: AtomicU64 = AtomicU64::new(0);
    if asked == 0 {
        system
    } else if *FOLLOW {
        followed_budget(asked, system, PEAK.fetch_max(system, Relaxed))
    } else {
        system.min(asked)
    }
}

fn refresh_look(l: &mut Look) {
    if l.at.is_some_and(|at| at.elapsed() < HELD) {
        return;
    }
    let asked = ASKED.load(Relaxed);
    let previous = l.figures;
    l.figures = crate::host::host().and_then(|h| h.video_memory()).map(|[system, used, ..]| Figures {
        budget: effective_budget(asked, system),
        system,
        used,
    });
    if let (Some(previous), Some(current)) = (previous, &mut l.figures) {
        current.budget = stable_budget(previous.budget, current.budget, &mut l.recover_at, Instant::now());
    } else {
        l.recover_at = None;
    }
    l.heaps = crate::texheap::bytes().map_or(0, |[heaps, _]| heaps);
    l.placed.refresh();
    l.at = Some(Instant::now());
    add(LOOKS, 1);
    OVER_TARGET.store(card_most(l.figures) > 0, Relaxed);
    if l.figures.is_some_and(|f| f.used > f.target()) {
        add(LOOKS_OVER, 1);
    }
    if let Some(host) = crate::host::host() {
        reserve_look(host, l.figures);
    }
}

const RESERVE_SMALL_CARD: u64 = 10 << 30;
const RESERVE_EVERY: Duration = Duration::from_secs(1);
const RESERVE_STEP: u64 = 32 << 20;
const RESERVE_SAID: u64 = 256 << 20;
const RESERVE_TRIES: u32 = 5;

fn reserve_on(host: &crate::host::Host) -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        let memory = host.adapter_memory();
        let set = std::env::var("SANJAKE_VRAM_RESERVE").ok();
        let asked = set.as_deref().map(|v| v.trim().to_ascii_lowercase());
        let on = match asked.as_deref() {
            Some("1" | "on" | "true" | "yes") => true,
            _ => false,
        };
        tracing::info!(
            on,
            card_mb = memory >> 20,
            "card memory: VRAM reservation for cards under 10 GiB (SANJAKE_VRAM_RESERVE={})",
            set.as_deref().map_or("auto", str::trim)
        );
        on
    })
}

struct Reservation {
    at: Option<Instant>,
    set: Option<u64>,
    refused: u32,
}

static RESERVATION: Mutex<Reservation> = Mutex::new(Reservation { at: None, set: None, refused: 0 });

fn reserve_look(host: &crate::host::Host, figures: Option<Figures>) {
    let Some(f) = figures else { return };
    if !reserve_on(host) {
        return;
    }
    let mut r = match RESERVATION.try_lock() {
        Ok(r) => r,
        Err(std::sync::TryLockError::Poisoned(e)) => e.into_inner(),
        Err(std::sync::TryLockError::WouldBlock) => return,
    };
    if r.refused >= RESERVE_TRIES || r.at.is_some_and(|at| at.elapsed() < RESERVE_EVERY) {
        return;
    }
    r.at = Some(Instant::now());
    let Some([[_, _, available, current], _]) = host.video_memory_groups() else { return };
    let target = available.max(current).min(f.budget);
    if target == 0
        || r.set.is_some_and(|s| s.abs_diff(target) < RESERVE_STEP && current.saturating_add(RESERVE_STEP) >= target)
    {
        return;
    }
    match host.reserve_video_memory(target) {
        Ok(()) => {
            let now = host.video_memory_groups().map_or(target, |[own, _]| own[3]);
            if r.set.is_none_or(|s| s.abs_diff(target) >= RESERVE_SAID) {
                tracing::info!(
                    reserved_mb = now >> 20,
                    asked_mb = target >> 20,
                    available_mb = available >> 20,
                    budget_mb = f.budget >> 20,
                    "card memory: VRAM reserved via SetVideoMemoryReservation (SANJAKE_VRAM_RESERVE)"
                );
            }
            (r.set, r.refused) = (Some(target), 0);
        }
        Err(e) => {
            r.refused += 1;
            if r.refused == 1 || r.refused == RESERVE_TRIES {
                tracing::warn!(
                    asked_mb = target >> 20,
                    error = %e,
                    "card memory: SetVideoMemoryReservation refused"
                );
            }
        }
    }
}

/// The card's memory as the layer goes by it this frame; `None`: the
/// system reports no figures.
pub(crate) fn figures() -> Option<Figures> {
    look().0
}

/// The texture detail the player asked for (`sanjake_game` `settings.rs`
/// `Target::TextureDetail`): how many levels below the title's choice every
/// streamed texture is asked for, 0 to 2. The title's own band choice is
/// replaced whole by one that takes this many bands off its answer
/// (`apps/sanjake` `hooks.rs` `stream_band`); the title then drops the
/// levels through its own jobs and sets its own views. Textures loaded
/// whole with their resource have no bands and keep every level.
static TEXTURE_DROP: AtomicU64 = AtomicU64::new(0);

/// Whether the title's band choice is the layer's (`stream_band` placed).
static TEXTURE_DROP_PLACED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The player's texture detail: `levels` below the title's choice.
pub fn ask_texture_drop(levels: u32) {
    let levels = levels.min(MOST_TEXTURE_DROP);
    if TEXTURE_DROP.swap(u64::from(levels), Relaxed) != u64::from(levels) {
        tracing::info!("card memory: streamed textures {levels} levels below the title's choice");
    }
}

/// The most levels [`ask_texture_drop`] takes: the bands are four, and the
/// coarsest stays.
const MOST_TEXTURE_DROP: u32 = 2;

/// The levels below the title's choice; read at every band the title
/// chooses.
pub fn texture_drop() -> u32 {
    TEXTURE_DROP.load(Relaxed) as u32
}

/// The levels below the title's choice for a texture the title put in
/// `band` (0 the coarsest, 3 the finest and nearest): the player's texture
/// detail, or the streaming pressure's where that asks for more
/// ([`Pressure`]). Called at every band the title chooses; the pressure is
/// stepped by the frame ([`pressure_tick`]), not here: the title chooses
/// bands only when it looks at a texture again, which may be seldom.
/// (LarpCity PR #5691.)
pub fn band_drop(band: u32) -> u32 {
    BAND_CALLS.fetch_add(1, Relaxed);
    let detail = if city_detail() { 0 } else { texture_drop() };
    detail.max(adaptive_drop(PRESSURE_LEVEL.load(Relaxed) as u32, band))
}

pub fn city_detail() -> bool {
    static ON: std::sync::LazyLock<bool> =
        std::sync::LazyLock::new(|| sanjake_core::switch::on("SANJAKE_CITY_DETAIL"));
    *ON
}

/// Bands chosen since the start, for the pressure's periodic line.
static BAND_CALLS: AtomicU64 = AtomicU64::new(0);

/// The levels the streaming pressure `level` takes off a texture in `band`:
/// only the far and middle bands, so what is in front of the
/// camera keeps its detail longest.
///
/// | level | bands 0-1 (far) | band 2 | band 3 (near) |
/// |-------|-----------------|--------|---------------|
/// | 0     | 0               | 0      | 0             |
/// | 1     | 1               | 0      | 0             |
/// | 2     | 1               | 1      | 0             |
/// | 3     | 2               | 1      | 0             |
/// | 4     | 2               | 1      | 0             |
/// (LarpCity PR #5691.)
pub(crate) fn adaptive_drop(level: u32, band: u32) -> u32 {
    // A pressure spike can outlast the drive if the title never revisits this texture.
    if band >= 3 {
        return 0;
    }
    let far = band <= 1;
    match level {
        0 => 0,
        1 => u32::from(far),
        2 => u32::from(band <= 2),
        // Leave an intermediate mip loaded before a texture enters the nearest band.
        _ => 1 + u32::from(far),
    }
}

/// The streaming pressure: how far the streamed textures are thinned below
/// the title's choice, by distance ([`adaptive_drop`]), so the title's
/// streamed pool and the card hold what is near and needed now.
///
/// The title's streaming is sized for a console's memory. On a small card
/// its pool fills, and the title then retries the loads refused at the
/// pool's budget without end: tens of millions of refusals a minute, each
/// under its pager's lock, the CPU spent on them and the refused models
/// (roads, faces) and their lighting left out (#3080). Thinning far textures
/// gives that room back to what is near, which the title then streams by its
/// own jobs; its own priorities and prefetch by motion stay its own.
///
/// Stepped once a frame: up one level after [`RAISE_FRAMES`] frames in a row
/// with refusals at the pool's budget or the card's use past its target;
/// down one after a calm of [`LOWER_FRAMES`] frames (no refusals, the card
/// under its target; a full pool that takes what it asks is calm:
/// [`full_pool_calm`]), the calm asked for doubling each time a lowering is
/// undone soon after ([`BOUNCE_FRAMES`]), up to [`MOST_BOUNCES`] doublings. A
/// card with room stays at level 0: nothing changes there.
/// (LarpCity PR #5691; full-pool calm from clancy-larp 1.9.9 `#CLANCY_STREAM_FULL_POOL_CALM`.)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Pressure {
    pub(crate) level: u32,
    /// Frames in a row under pressure, and calm.
    hot: u32,
    calm: u32,
    /// Lowerings undone soon after, which lengthen the calm asked for.
    bounces: u32,
    /// Frames since the last lowering (saturating).
    since_lower: u32,
}

/// One frame's figures for [`Pressure::step`].
/// (LarpCity PR #5691.)
#[derive(Debug, Clone, Copy)]
pub(crate) struct Sample {
    /// Refusals remaining after accounting for an increase in the pool budget.
    pub(crate) refused: u64,
    /// The pool's use in thousandths of its budget.
    pub(crate) pool_milli: u64,
    /// Whether a full pool holds the level (`SANJAKE_STREAM_FULL_POOL_CALM=0`).
    pub(crate) full_holds: bool,
    /// The level the card's own use raises the pressure to ([`card_most`]).
    pub(crate) card_most: u32,
}

pub(crate) const MOST_PRESSURE: u32 = 4;
/// The most the card past its target raises the pressure to (far and middle
/// bands thinned, the nearest whole).
const CARD_OVER_MOST: u32 = 2;
const RAISE_FRAMES: u32 = 8;
const LOWER_FRAMES: u32 = 150;
const BOUNCE_FRAMES: u32 = 300;
const MOST_BOUNCES: u32 = 3;
/// The pool is full at this many thousandths of its budget.
const POOL_FULL_MILLI: u64 = 950;

/// The level the card's use alone raises the pressure to: none under the
/// target, [`CARD_OVER_MOST`] past it, every level past the budget itself.
/// Past the budget the system pages the process's memory out to RAM and the
/// frames that touch it stall. Far and middle textures yield space,
/// and the level comes back down once the use is under the budget again.
fn card_most(f: Option<Figures>) -> u32 {
    match f {
        Some(f) if f.budget == 0 => 0,
        Some(f) if f.used > f.budget => MOST_PRESSURE,
        Some(f) if f.used > f.target() => CARD_OVER_MOST,
        _ => 0,
    }
}

/// The refusals of a frame that count as a shortage: all of them, less those
/// at the budget while the elastic budget actually rose for them.
fn shortage(refused: u64, for_budget: u64, grew: bool) -> u64 {
    if grew { refused.saturating_sub(for_budget) } else { refused }
}

impl Default for Pressure {
    fn default() -> Self {
        Self::NEW
    }
}

impl Pressure {
    /// At level 0, with no lowering behind it.
    const NEW: Pressure = Pressure { level: 0, hot: 0, calm: 0, bounces: 0, since_lower: u32::MAX };

    /// Steps by one frame's figures; the new level if it changed.
    pub(crate) fn step(&mut self, s: Sample) -> Option<u32> {
        self.since_lower = self.since_lower.saturating_add(1);
        // The card past its target raises only to CARD_OVER_MOST and holds
        // there, so near textures stay sharp; past its budget it raises to
        // the most, and the title's pool refusing loads raises to the most
        // too, because a starved stream pool leaves models and roads out.
        let card_pressed = self.level < s.card_most;
        let pressed = s.refused > 0 || card_pressed;
        if pressed {
            self.calm = 0;
            self.hot += 1;
            if self.hot >= RAISE_FRAMES && self.level < MOST_PRESSURE {
                self.hot = 0;
                if self.since_lower <= BOUNCE_FRAMES {
                    self.bounces = (self.bounces + 1).min(MOST_BOUNCES);
                }
                self.level += 1;
                return Some(self.level);
            }
            return None;
        }
        self.hot = 0;
        // A full pool that takes what it asks is calm: the title keeps it
        // full as a cache, and holding for it kept the far textures thinned
        // for the rest of the run after one peak. Held only by the old rule.
        let full_holds = s.full_holds && s.pool_milli >= POOL_FULL_MILLI;
        if full_holds || (s.card_most > 0 && self.level <= s.card_most) {
            self.calm = 0;
            return None;
        }
        self.calm += 1;
        if self.level > 0 && self.calm >= LOWER_FRAMES << self.bounces {
            self.calm = 0;
            self.level -= 1;
            self.since_lower = 0;
            if self.level == 0 {
                self.bounces = self.bounces.saturating_sub(1);
            }
            return Some(self.level);
        }
        None
    }
}

/// [`Pressure::level`], read at every band.
static PRESSURE_LEVEL: AtomicU64 = AtomicU64::new(0);
static OVER_TARGET: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

// Reclaim idle memory even when the player disables mip demotion.
pub(crate) fn over_target() -> bool {
    OVER_TARGET.load(Relaxed)
}

/// The frame the pressure was last stepped in.
static PRESSURE_FRAME: AtomicU64 = AtomicU64::new(u64::MAX);
/// The pressure and the refusal counts (all, then for the budget) at its last step.
static PRESSURE: Mutex<(Pressure, [u64; 2])> = Mutex::new((Pressure::NEW, [0; 2]));

/// Whether a full streamed pool with no refusals and the card under its target
/// counts as calm (`SANJAKE_STREAM_FULL_POOL_CALM`, on unless `0`/`off`).
fn full_pool_calm() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        let name = "SANJAKE_STREAM_FULL_POOL_CALM";
        let on = crate::enabled_by_default(name);
        tracing::info!(on, "streaming pressure: a full pool that takes what it asks counts as calm ({name})");
        on
    })
}

/// Whether the streaming pressure may thin far textures: off by default
/// (`SANJAKE_STREAM_PRESSURE=1` enables); the elastic budget and summary line go on.
fn pressure_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        let on = matches!(
            std::env::var("SANJAKE_STREAM_PRESSURE").ok().as_deref().map(str::trim),
            Some("1" | "on" | "true" | "yes")
        );
        tracing::info!(on, "streaming pressure: far streamed textures may be thinned (SANJAKE_STREAM_PRESSURE)");
        on
    })
}

/// Steps the pressure once for the title's frame `frame`; called as the
/// frame begins (`crate::frame`). A second call for the same frame does
/// nothing.
/// (LarpCity PR #5691: compaction cadence hook.)
pub(crate) fn pressure_tick(frame: u64) {
    let last = PRESSURE_FRAME.load(Relaxed);
    if last == frame || PRESSURE_FRAME.compare_exchange(last, frame, Relaxed, Relaxed).is_err() {
        return;
    }
    let Some((refused_total, budget_total, used, budget)) = crate::pager::pressure_sample() else { return };
    let card = figures();
    let card_level = card_most(card);
    // The pool's budget follows a new scene's demand while the card has room
    // (`crate::pager` "The elastic budget"), outside the pressure's lock. A
    // refusal the budget rises for this frame is no shortage.
    let next_budget = card.and_then(|f| {
        let room = if f.budget.saturating_sub(f.used) < RESERVE_LEAST { 0 } else { texture_heap_room() };
        crate::pager::elastic_tick(frame, f.used, room, f.target())
    });
    let Ok(mut g) = PRESSURE.try_lock() else { return };
    let (p, seen) = &mut *g;
    let refused = refused_total.saturating_sub(seen[0]);
    let for_budget = budget_total.saturating_sub(seen[1]);
    *seen = [refused_total, budget_total];
    let grew = next_budget.is_some_and(|next| next > budget);
    let short = shortage(refused, for_budget, grew);
    let pool_milli = if budget == 0 { 0 } else { (u128::from(used) * 1000 / u128::from(budget)) as u64 };
    if frame % SUMMARY_FRAMES == 0 {
        summary(p.level, used, budget, refused);
    }
    let full_holds = !full_pool_calm();
    if let Some(level) = pressure_on()
        .then(|| p.step(Sample { refused: short, pool_milli, full_holds, card_most: card_level }))
        .flatten()
    {
        PRESSURE_LEVEL.store(u64::from(level), Relaxed);
        tracing::info!(
            level,
            pool_mb = used >> 20,
            budget_mb = budget >> 20,
            dxgi_budget_mb = ?card.map(|f| f.system >> 20),
            local_used_mb = ?card.map(|f| f.used >> 20),
            detail_target_mb = ?card.map(|f| f.target() >> 20),
            refused,
            short,
            card_over = card_level > 0,
            card_over_budget = card_level == MOST_PRESSURE,
            "streaming pressure: far streamed textures thinned to level {level} of {MOST_PRESSURE} (0: as the title \
             chooses); the nearest keep their requested detail"
        );
    }
}

/// Free space in the texture heaps the pool's next textures are placed in,
/// less one heap (the allocator keeps one empty): room under the card's
/// target for the elastic budget (`crate::pager`).
/// (LarpCity PR #5691.)
fn texture_heap_room() -> u64 {
    crate::texheap::bytes().map_or(0, |[heaps, taken]| {
        heaps.saturating_sub(taken).saturating_sub(crate::texheap::block())
    })
}

/// Frames between two [`summary`] lines (about half a minute at 30).
const SUMMARY_FRAMES: u64 = 900;

/// The card's memory in one line, in every build: the use against the
/// budget and target, the streamed textures' heaps and what they hold, the
/// compaction (`crate::mips` `compact`), the pool and the pressure. The
/// figures a run on a small card is judged by.
/// (LarpCity PR #5691.)
fn summary(level: u32, pool: u64, pool_budget: u64, refused: u64) {
    let mb = |b: u64| b >> 20;
    let Some(f) = figures() else { return };
    let (heaps, taken) = crate::texheap::blocks()
        .zip(crate::texheap::bytes())
        .map_or((0, 0), |([_, pooled, all], [_, taken])| (pooled, taken.saturating_sub(all.saturating_sub(pooled))));
    let [moved, moved_bytes, dropped, no_room] = crate::mips::compacted();
    let a = crate::hostmem::now();
    let pools = a
        .largest(crate::hostmem::Place::Card)
        .iter()
        .map(|(pool, bytes)| format!("{pool:?} {}", mb(*bytes)))
        .collect::<Vec<_>>()
        .join(", ");
    let free = mb(a.free[crate::hostmem::Place::Card as usize]);
    tracing::info!(
        pools = %pools,
        free_in_layer_heaps_mb = free,
        streamed_free_mb = mb(a.streamed_free),
        buffer_free_mb = mb(a.free[crate::hostmem::Place::Card as usize].saturating_sub(a.streamed_free)),
        dxgi_budget_mb = mb(f.system),
        card_mb = mb(f.used),
        budget_mb = mb(f.budget),
        target_mb = mb(f.target()),
        heaps_mb = mb(heaps),
        taken_mb = mb(taken),
        kept_mb = mb(crate::mips::kept_bytes()),
        moved,
        moved_mb = mb(moved_bytes),
        dropped,
        no_room,
        pool_mb = mb(pool),
        pool_budget_mb = mb(pool_budget),
        budget_refusals_total = crate::pager::budget_refusals(),
        demand_steps = crate::pager::demand_steps(),
        refused,
        level,
        // (Each host pipeline's code lies in the card's memory in no pool:
        // what the driver holds grows with them.)
        pipelines = { let [made, loaded, ..] = crate::pipeline::host_counts(); made + loaded },
        "card memory summary"
    );
    if f.used > f.target() {
        tracing::info!("placed buffer heaps under pressure: {}", crate::heaps::line());
    }
}

/// The streaming pressure's level now, for the menu and the panel.
/// (LarpCity PR #5691.)
pub fn pressure_level() -> u32 {
    PRESSURE_LEVEL.load(Relaxed) as u32
}

/// The title's band choice is the layer's: [`ask_texture_drop`] reaches it.
pub fn texture_drop_placed() {
    TEXTURE_DROP_PLACED.store(true, Relaxed);
}

/// The texture detail's line for the menu: empty when it takes effect.
pub fn texture_drop_status() -> String {
    if TEXTURE_DROP_PLACED.load(Relaxed) {
        String::new()
    } else {
        sanjake_core::i18n::text("status.texture_drop_inactive").to_owned()
    }
}

/// Whether the streamed textures' heaps may grow by `bytes`: the use, with
/// what those heaps grew by since the frame's look, stays at or under the
/// target. With no figures, they may.
pub(crate) fn may_grow(bytes: u64) -> bool {
    let (f, at_look, copies) = {
        let mut l = LOOK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        refresh_look(&mut l);
        let Some(f) = l.figures else { return true };
        (f, l.heaps, l.placed.bytes)
    };
    let grown = crate::texheap::bytes().map_or(0, |[heaps, _]| heaps.saturating_sub(at_look));
    bytes <= f.target().saturating_sub(f.used).saturating_sub(grown).saturating_sub(copies)
}

/// Whether a copy of title memory of `bytes` may be made in the card's
/// memory instead of the PC's (`crate::shadow`): with it the use stays
/// under the placement limit ([`placement_cap`]). Copies are made as
/// the world loads, before its textures and targets are on the card: the
/// unused share is theirs.
/// With no figures, it may. What was allowed since the frame's look is
/// counted with the use: a load makes many copies between two looks.
pub(crate) fn try_place<T>(bytes: u64, create: impl FnOnce() -> Option<T>) -> Option<T> {
    let mut look = LOOK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    refresh_look(&mut look);
    let Some(f) = look.figures else {
        drop(look);
        return create();
    };
    let room = placement_room_since(f, look.placed.bytes, upscaler_on());
    if !look.placed.reserve(bytes, room) {
        return None;
    }
    drop(look);
    let result = create();
    LOOK.lock().unwrap_or_else(std::sync::PoisonError::into_inner).placed.finish(bytes, result.is_some());
    result
}

/// Uploaded objects may spill only on constrained cards.
pub(crate) fn try_upload<T>(bytes: u64, create: impl FnOnce() -> Option<T>) -> Option<T> {
    if tight_budget() { try_place(bytes, create) } else { create() }
}

fn placement_room_since(f: Figures, placed: u64, upscaler: bool) -> u64 {
    placement_cap(f.budget, upscaler).saturating_sub(f.used.saturating_add(placed))
}

/// What the copies leave on a card under [`SHARE_UNDER`] for Ray
/// Reconstruction or frame generation, past the fifth: their own targets
/// and input copies, and what NGX and Streamline make for themselves, which
/// no pool names. An estimate, not a measurement: at a 1440p render the
/// guides are about 100 MB and frame generation's input copies 30 to 45 MB
/// a frame held, and the runtimes' own share is not reported.
const UPSCALER_ROOM: u64 = 512 << 20;

/// Copies can use up to 80% of the budget on large cards, or 60% less [`UPSCALER_ROOM`] on a card under
/// [`SHARE_UNDER`] with Ray Reconstruction or frame generation on. A copy
/// past it is placed in the PC's memory, which costs reads over the bus;
/// past the budget the system pages and the device is removed.
fn placement_cap(budget: u64, upscaler: bool) -> u64 {
    if budget >= SHARE_UNDER {
        return budget / 10 * 8;
    }
    // The native streaming pool can fill after these optional copies have already been placed.
    let cap = budget / 10 * 6;
    if upscaler { cap.saturating_sub(UPSCALER_ROOM) } else { cap }
}

/// Whether Ray Reconstruction or frame generation is on, so takes card
/// memory of its own ([`placement_cap`]).
fn upscaler_on() -> bool {
    crate::rr::ready() || crate::dlssfg::generated_each() > 0 || crate::xefg::presents()
}

// Vodka #1008: start looking for fragmentation before optional placements stop.
pub(crate) fn compaction_threshold(f: Figures) -> u64 {
    f.target().saturating_sub(256 << 20).min(placement_cap(f.budget, upscaler_on()))
}

fn placement_room() -> u64 {
    let mut look = LOOK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    refresh_look(&mut look);
    look.figures.map_or(0, |f| placement_room_since(f, look.placed.bytes, upscaler_on()))
}

/// Whether the host copies of the title's alias pool share memory as the
/// title's resources share pages (`crate::poolheap`): on a card whose
/// budget is under [`SHARE_UNDER`]. Sharing saves memory and nothing else,
/// so a card with room keeps a host copy of its own for each resource.
/// `SANJAKE_ALIAS_SHARE=1` or `0` says it for the run, whatever the card.
pub(crate) fn share_pool() -> bool {
    static ASKED: std::sync::LazyLock<Option<bool>> =
        std::sync::LazyLock::new(|| match std::env::var("SANJAKE_ALIAS_SHARE").as_deref() {
            Ok("1") => Some(true),
            Ok("0") => Some(false),
            _ => None,
        });
    // By the first figures there are, and then for the run: the budget
    // moves while the title runs, and a pool laid out is not taken apart.
    static BY_BUDGET: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    ASKED.unwrap_or_else(|| match BY_BUDGET.get() {
        Some(&share) => share,
        None => figures().is_some_and(|f| *BY_BUDGET.get_or_init(|| f.budget < SHARE_UNDER)),
    })
}

/// Whether the card's budget is under [`SHARE_UNDER`] (e.g. 8 GB GPUs),
/// independent of `SANJAKE_ALIAS_SHARE`: used to pick smaller streamed-texture
/// pool blocks to curb heap slack and WDDM paging near the VRAM budget.
pub(crate) fn tight_budget() -> bool {
    static TIGHT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    match TIGHT.get() {
        Some(&tight) => tight,
        None => figures().is_some_and(|f| *TIGHT.get_or_init(|| f.budget < SHARE_UNDER)),
    }
}

/// The budget under which the alias pool's host copies share memory
/// ([`share_pool`]): as a Series S, with a host copy each, the layer held
/// 9.4 to 9.7 GB on the card. (The system's budget is under the card's
/// size: a card of 10 GB has about 9.)
const SHARE_UNDER: u64 = 10 << 30;

// What was given up and what went past the target, since the last line.
const LOOKS: usize = 0;
const LOOKS_OVER: usize = 1;
/// Kept textures dropped for the target, and their bytes.
pub(crate) const KEPT_DROPPED: usize = 2;
pub(crate) const KEPT_DROPPED_BYTES: usize = 3;
/// Textures placed in a heap made past the target (no room in the heaps
/// there were), and textures larger than a heap, given one of their own.
pub(crate) const PAST_TARGET: usize = 4;
pub(crate) const OWN_HEAP: usize = 5;
/// Streamed textures placed; those of them placed on 4 KiB, and the bytes
/// that took less than the default alignment would have
/// (`crate::texheap`).
pub(crate) const PLACED: usize = 6;
pub(crate) const PLACED_SMALL: usize = 7;
pub(crate) const PLACED_SMALL_SAVED: usize = 8;
const COUNTS: usize = 9;

static COUNT: [AtomicU64; COUNTS] = [const { AtomicU64::new(0) }; COUNTS];

/// Counts `n` of `what` (one of the constants above).
pub(crate) fn add(what: usize, n: u64) {
    COUNT[what].fetch_add(n, Relaxed);
}

/// The budget's part of the account's line (`crate::hostmem` `line`), with
/// `kept` bytes of kept textures and the account `a`; the counts are since
/// the last call.
pub(crate) fn line(a: &crate::hostmem::Account, kept: u64) -> String {
    let c: [u64; COUNTS] = std::array::from_fn(|i| COUNT[i].swap(0, Relaxed));
    let mb = |b: u64| b >> 20;
    let Some(f) = figures() else {
        return "; the card's budget: the system reports no figures, so nothing is bounded".to_owned();
    };
    let mut by = [0u64; CLASSES.len()];
    for (pool, bytes) in a.largest(crate::hostmem::Place::Card) {
        by[class(pool) as usize] += bytes;
    }
    // The kept textures are the streamed pool's cache; the heaps' free
    // space is nobody's.
    let kept = kept.min(by[Class::TitleDemand as usize]);
    by[Class::TitleDemand as usize] -= kept;
    by[Class::Cache as usize] += kept + a.free[crate::hostmem::Place::Card as usize];
    let named: u64 = by.iter().sum();
    by[Class::Required as usize] += f.used.saturating_sub(named);
    let classes = CLASSES.iter().map(|&(class, name)| format!("{name} {}", mb(by[class as usize]))).collect::<Vec<_>>().join(", ");
    let heaps = crate::texheap::blocks().map_or(String::new(), |[blocks, pooled, all]| {
        let taken = crate::texheap::bytes().map_or(0, |[_, taken]| taken.saturating_sub(all.saturating_sub(pooled)));
        let [moved, moved_bytes, dropped, no_room] = crate::mips::compacted();
        format!(
            "; the streamed textures' heaps: {blocks} blocks ({} MB pooled, {} MB of them taken), {} MB in heaps of one \
             texture; compacted since the start: {moved} textures moved ({} MB), {dropped} kept ones dropped from \
             sparse heaps, {no_room} moves with no room",
            mb(pooled),
            mb(taken),
            mb(all.saturating_sub(pooled)),
            mb(moved_bytes)
        )
    });
    format!(
        "; the card's budget: target {} of a budget of {}{}, the use {} it by {}; by class: {classes} (what no pool names \
         is with the required){heaps}; since the last line: {} of {} looks over the target, {} kept textures dropped for \
         it ({} MB), {} textures placed in a heap made past it, {} given a heap of their own; of {} streamed textures \
         placed {} on 4 KiB, {} MB less than at 64 KiB",
        mb(f.target()),
        mb(f.budget),
        if ASKED.load(Relaxed) != 0 && f.budget < f.system {
            " (manual cap or delayed recovery)"
        } else if f.budget < f.system {
            " (delayed recovery)"
        } else {
            ""
        },
        if f.used > f.target() { "over" } else { "under" },
        mb(f.used.abs_diff(f.target())),
        c[LOOKS_OVER],
        c[LOOKS],
        c[KEPT_DROPPED],
        mb(c[KEPT_DROPPED_BYTES]),
        c[PAST_TARGET],
        c[OWN_HEAP],
        c[PLACED],
        c[PLACED_SMALL],
        mb(c[PLACED_SMALL_SAVED]),
    )
}


#[cfg(test)]
mod tests {
    use super::*;

    const GIB: u64 = 1 << 30;
    /// A Series S-like budget: what the system gives an 8 GB card.
    const EIGHT_GB_BUDGET: u64 = 71 * GIB / 10;

    #[test]
    fn named_budget_tracks_losses_without_exceeding_the_system_budget() {
        assert_eq!(followed_budget(8 * GIB, 16 * GIB, 0), 8 * GIB);
        assert_eq!(followed_budget(8 * GIB, 15 * GIB, 16 * GIB), 7 * GIB);
        assert_eq!(followed_budget(8 * GIB, 7 * GIB, 16 * GIB), 4 * GIB);
        assert_eq!(followed_budget(8 * GIB, 3 * GIB, 16 * GIB), 3 * GIB);
    }

    #[test]
    fn an_eight_gb_card_keeps_room_for_the_upscaler_and_frame_generation() {
        let plain = placement_cap(EIGHT_GB_BUDGET, false);
        let upscaled = placement_cap(EIGHT_GB_BUDGET, true);
        assert_eq!(plain, EIGHT_GB_BUDGET / 10 * 6);
        assert_eq!(plain - upscaled, UPSCALER_ROOM);
        let f = Figures { budget: EIGHT_GB_BUDGET, system: EIGHT_GB_BUDGET, used: 3 * GIB };
        assert_eq!(placement_room_since(f, 0, true), upscaled - 3 * GIB);
        assert_eq!(placement_room_since(f, 0, false), plain - 3 * GIB);
        // A placement that fits under four fifths but eats the upscaler's room is refused.
        let f = Figures { used: upscaled, ..f };
        assert_eq!(placement_room_since(f, 0, true), 0);
        assert!(placement_room_since(f, 0, false) >= UPSCALER_ROOM);
    }

    #[test]
    fn cards_with_room_place_as_before_with_the_upscaler_on() {
        for budget in [SHARE_UNDER, 15 * GIB, 16 * GIB, 22 * GIB, 24 * GIB] {
            assert_eq!(placement_cap(budget, true), budget / 10 * 8, "budget {} MB", budget >> 20);
            assert_eq!(placement_cap(budget, false), budget / 10 * 8);
        }
    }

    #[test]
    fn the_target_is_unchanged_by_the_upscaler_room() {
        let f = Figures { budget: EIGHT_GB_BUDGET, system: EIGHT_GB_BUDGET, used: 0 };
        assert_eq!(f.target(), EIGHT_GB_BUDGET - EIGHT_GB_BUDGET / 32);
    }

    // LarpCity PR #5691: the streaming pressure.
    const PRESSED: Sample = Sample { refused: 1000, pool_milli: 1000, full_holds: false, card_most: 0 };
    const CALM: Sample = Sample { refused: 0, pool_milli: 700, full_holds: false, card_most: 0 };

    fn run(p: &mut Pressure, s: Sample, frames: u32) -> Vec<u32> {
        (0..frames).filter_map(|_| p.step(s)).collect()
    }

    #[test]
    fn a_busy_pool_recovers_one_level_per_150_calm_frames() {
        let mut p = Pressure { level: MOST_PRESSURE, ..Pressure::NEW };
        let busy = Sample { pool_milli: 999, ..CALM };
        for level in (0..MOST_PRESSURE).rev() {
            assert!(run(&mut p, busy, 149).is_empty());
            assert_eq!(p.step(busy), Some(level));
        }
    }

    #[test]
    fn pressure_preserves_the_nearest_band() {
        for level in 0..=MOST_PRESSURE {
            assert_eq!(adaptive_drop(level, 3), 0);
            for band in 0..3 {
                assert!(adaptive_drop(level, band) >= adaptive_drop(level, band + 1), "level {level} band {band}");
            }
            if level < MOST_PRESSURE {
                for band in 0..=3 {
                    assert!(adaptive_drop(level, band) <= adaptive_drop(level + 1, band));
                }
            }
        }
        assert_eq!((0..=3).map(|b| adaptive_drop(0, b)).collect::<Vec<_>>(), [0, 0, 0, 0]);
        assert_eq!((0..=3).map(|b| adaptive_drop(1, b)).collect::<Vec<_>>(), [1, 1, 0, 0]);
        assert_eq!((0..=3).map(|b| adaptive_drop(MOST_PRESSURE, b)).collect::<Vec<_>>(), [2, 2, 1, 0]);
    }

    #[test]
    fn a_card_with_room_is_never_thinned() {
        let mut p = Pressure::default();
        assert!(run(&mut p, CALM, 10_000).is_empty());
        let full = Sample { refused: 0, pool_milli: 950, full_holds: false, card_most: 0 };
        assert!(run(&mut p, full, 10_000).is_empty());
        assert_eq!(p.level, 0);
    }

    #[test]
    fn refusals_raise_fast_and_calm_lowers_slowly() {
        let mut p = Pressure::default();
        assert_eq!(run(&mut p, PRESSED, RAISE_FRAMES * MOST_PRESSURE), [1, 2, 3, 4]);
        // Held at the most.
        assert!(run(&mut p, PRESSED, 1000).is_empty());
        // The old rule: a full pool that takes what it asks for holds the level.
        let held = Sample { refused: 0, pool_milli: 990, full_holds: true, card_most: 0 };
        assert!(run(&mut p, held, 10_000).is_empty());
        assert_eq!(run(&mut p, CALM, LOWER_FRAMES - 1), Vec::<u32>::new());
        assert_eq!(run(&mut p, CALM, 1), [3]);
        // Default full-pool calm: a full pool with no refusals lowers after the calm.
        let full = Sample { refused: 0, pool_milli: 990, full_holds: false, card_most: 0 };
        assert_eq!(run(&mut p, full, LOWER_FRAMES), [2]);
        // The card past its target presses as refusals do.
        let mut q = Pressure::default();
        assert_eq!(run(&mut q, Sample { refused: 0, pool_milli: 500, full_holds: false, card_most: CARD_OVER_MOST }, RAISE_FRAMES), [1]);
    }

    #[test]
    fn refusals_at_a_growing_budget_are_no_shortage() {
        assert_eq!(shortage(10, 4, true), 6);
        assert_eq!(shortage(10, 4, false), 10);
        assert_eq!(shortage(4, 4, true), 0);
        // Only the card's own level can raise the pressure when no refusal counts.
        let mut p = Pressure::default();
        let quiet = Sample { refused: shortage(5000, 5000, true), pool_milli: 1000, full_holds: false, card_most: 0 };
        assert!(run(&mut p, quiet, 10_000).is_empty());
        assert_eq!(p.level, 0);
    }

    #[test]
    fn card_use_alone_raises_according_to_target_and_budget() {
        let f = |used: u64| Figures { budget: EIGHT_GB_BUDGET, system: EIGHT_GB_BUDGET, used };
        let target = f(0).target();
        assert_eq!(card_most(Some(Figures { budget: 0, ..f(1) })), 0);
        assert_eq!(card_most(Some(f(0))), 0);
        assert_eq!(card_most(Some(f(target))), 0);
        assert_eq!(card_most(Some(f(target + 1))), CARD_OVER_MOST);
        assert_eq!(card_most(Some(f(EIGHT_GB_BUDGET + 1))), MOST_PRESSURE);
        assert_eq!(card_most(None), 0);
    }

    #[test]
    fn budget_cuts_are_immediate_and_recovery_is_gradual() {
        let mut at = None;
        let now = Instant::now();
        let low = 5 * GIB;
        let high = 7 * GIB;
        assert_eq!(stable_budget(high, low, &mut at, now), low);
        assert_eq!(stable_budget(low, high, &mut at, now), low);
        assert_eq!(stable_budget(low, high, &mut at, now + Duration::from_secs(3)), low + GIB / 2);
        assert_eq!(stable_budget(low + GIB / 2, low, &mut at, now + Duration::from_secs(4)), low);
    }

    #[test]
    fn target_reserves_one_thirty_second_or_at_least_160_mib() {
        let f = |budget: u64| Figures { budget, system: budget, used: 0 };
        assert_eq!(f(6307 << 20).target() >> 20, 6109);
        assert_eq!(f(4096 << 20).target(), (4096 - 160) << 20);
        assert_eq!(f(128 << 20).target(), 0);
        // A large one a thirty-second.
        assert_eq!(f(16 << 30).target(), (16 << 30) - (512 << 20));
    }

    #[test]
    fn the_card_past_its_budget_raises_to_the_most_and_past_target_only_to_card_over_most() {
        const OVER_BUDGET: Sample = Sample { refused: 0, pool_milli: 500, full_holds: false, card_most: MOST_PRESSURE };
        let mut p = Pressure::default();
        // Past the OS budget the system pages: all the way to the most, as refusals do.
        assert_eq!(run(&mut p, OVER_BUDGET, 100_000), (1..=MOST_PRESSURE).collect::<Vec<_>>());
        assert_eq!(adaptive_drop(p.level, 3), 0);
        const OVER: Sample = Sample { refused: 0, pool_milli: 500, full_holds: false, card_most: CARD_OVER_MOST };
        let mut q = Pressure::default();
        // Past the layer's target only: far and middle bands, the nearest stays whole.
        assert_eq!(run(&mut q, OVER, 100_000), (1..=CARD_OVER_MOST).collect::<Vec<_>>());
        assert_eq!(adaptive_drop(q.level, 3), 0);
        // Refusals raise past it; the card past its target alone then
        // lowers back to its most, not below.
        let hot = Sample { refused: 5, pool_milli: 1000, full_holds: false, card_most: CARD_OVER_MOST };
        assert_eq!(run(&mut q, hot, RAISE_FRAMES * 2), [3, 4]);
        let levels = run(&mut q, OVER, 1_000_000);
        assert_eq!(levels.last(), Some(&CARD_OVER_MOST));
        assert!(levels.iter().all(|&l| l >= CARD_OVER_MOST));
    }

    #[test]
    fn a_lowering_undone_soon_after_asks_for_a_longer_calm() {
        let mut p = Pressure::default();
        run(&mut p, PRESSED, RAISE_FRAMES * 2);
        assert_eq!(p.level, 2);
        assert_eq!(run(&mut p, CALM, LOWER_FRAMES), [1]);
        // Pressed again at once: a bounce.
        assert_eq!(run(&mut p, PRESSED, RAISE_FRAMES), [2]);
        assert_eq!(p.bounces, 1);
        assert!(run(&mut p, CALM, LOWER_FRAMES * 2 - 1).is_empty());
        assert_eq!(run(&mut p, CALM, 1), [1]);
        // Bounces are bounded.
        for _ in 0..10 {
            run(&mut p, PRESSED, RAISE_FRAMES);
            run(&mut p, CALM, LOWER_FRAMES << MOST_BOUNCES);
        }
        assert!(p.bounces <= MOST_BOUNCES);
    }
}
