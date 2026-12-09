//! The Clubhouse's backdrop: the hour's sky and the court photos fading under it.

use super::*;

/// The hour's sky, opaque, then the disc's court photo (568x256: soft at 1080p) over it, slowly panning, as a few
/// offset see-through taps: a soft backdrop tinted by the sky rather than a blurry picture (the splash's trick).
pub(super) fn backdrop(
    d: &mut Draw,
    m: &Menu,
    view: [f32; 4],
    t: f32,
    top: [f32; 3],
    low: [f32; 3],
    wash: f32,
) {
    let [l, v0, r, v1] = view;
    d.anchor = Anchor::Centre;
    // the photo a little wider than the view, panning, cut to it
    let pan = (t * 0.15).sin() * 20.0;
    let rect = [l - 40.0 + pan, v0, r - l + 80.0, v1 - v0];
    // B806: the court changes every half minute, the next one fading in over the old before the old fades out
    let courts = backdrop_courts(m);
    let mix = backdrop_mix(t, courts.len());
    // B999: a disc court's photo is drawn as its soft picture (the sky and the copies below mixed into one, opaque);
    // the sky is drawn only under a photo that isn't one (a court mod's, or one not mixed yet)
    let raw = std::env::var("HST_CLUB_RAW").is_ok();
    let soft: Vec<_> = mix
        .iter()
        .map(|&(k, _)| if raw { None } else { super::super::soft_backdrop::soft_photo(d, m, courts[k], rect, top, low, wash) })
        .collect();
    // fine steps: 12 showed bands
    let n = if soft.iter().all(Option::is_some) { 0 } else { 96 };
    let step = (v1 - v0) / n.max(1) as f32;
    for k in 0..n {
        let f = k as f32 / (n - 1) as f32;
        let c = [0, 1, 2].map(|i| top[i] + (low[i] - top[i]) * f);
        d.q(
            Tex::Solid,
            [0.0; 4],
            [
                l,
                v0 + step * k as f32,
                r - l,
                (step + 1.0).min(v1 - v0 - step * k as f32),
            ],
            c,
            128.0,
        );
    }
    let from = d.out.len();
    for ((k, fade), soft) in mix.into_iter().zip(soft) {
        let court = courts[k];
        if let Some(q) = soft {
            d.out.push(super::super::Quad { alpha: 128.0 * fade, ..q });
        } else if raw {
            let n = d.out.len();
            super::super::court_picture(d, m, court, rect);
            d.out[n..].iter_mut().for_each(|q| q.alpha *= fade);
        } else {
            for (j, [dx, dy]) in super::super::soft_backdrop::TAPS
                .into_iter()
                .enumerate()
            {
                let n = d.out.len();
                super::super::court_picture(
                    d,
                    m,
                    court,
                    [rect[0] + dx, rect[1] + dy, rect[2], rect[3]],
                );
                d.out[n..]
                    .iter_mut()
                    .for_each(|q| q.alpha = (128.0 - wash) / (j + 1) as f32 * fade);
            }
        }
    }
    clip(d, from, view);
}

/// B806: how long the backdrop holds a court (s, the fade included) and how long the fade to the next one takes.
pub(super) const BACKDROP_HOLD: f32 = 30.0;
pub(super) const BACKDROP_FADE: f32 = 8.0;

/// B806: the courts the backdrop walks through: the stock ones in the court strip's order from court 3 (the photo
/// it always showed first), then the court mods loaded.
pub(super) fn backdrop_courts(m: &Menu) -> Vec<usize> {
    let first = super::super::STRIP
        .iter()
        .position(|&c| c == 3)
        .unwrap_or(0);
    super::super::STRIP[first..]
        .iter()
        .chain(&super::super::STRIP[..first])
        .copied()
        .chain(super::super::court_mods::values(m))
        .collect()
}

/// B806: the backdrop's courts at `t` (s) among `n`, each by its place in the list and how opaque (0-1), the lower
/// one first: one court for most of its half minute; over the last few seconds the next one fades in over it, then it
/// fades out under the next, so the picture never cuts and never dims through the sky.
pub(super) fn backdrop_mix(t: f32, n: usize) -> Vec<(usize, f32)> {
    let n = n.max(1);
    let t = t.max(0.0);
    let k = (t / BACKDROP_HOLD) as usize % n;
    let into = t % BACKDROP_HOLD - (BACKDROP_HOLD - BACKDROP_FADE);
    if into <= 0.0 || n == 1 {
        return vec![(k, 1.0)];
    }
    let f = into / BACKDROP_FADE;
    vec![
        (k, (2.0 - 2.0 * f).min(1.0)),
        ((k + 1) % n, (2.0 * f).min(1.0)),
    ]
}

/// B806: the chosen tile breathes in and out (2.5 %, as the list menu's chosen row and the disc start page's pill).
pub(super) fn breath(t: f32) -> f32 {
    1.0 + 0.025 * (t * 3.0).sin()
}

/// The hour the sky follows: `HST_CLUB_HOUR` (for shots), else the local clock's (read again every half minute).
pub(super) fn hour(clock: f32) -> f32 {
    static AT: AtomicU64 = AtomicU64::new(u64::MAX);
    static FIXED: std::sync::LazyLock<Option<f32>> = std::sync::LazyLock::new(|| {
        std::env::var("HST_CLUB_HOUR")
            .ok()
            .and_then(|h| h.parse().ok())
    });
    if let Some(h) = *FIXED {
        return h;
    }
    let was = AT.load(Relaxed);
    let (read, h) = (
        f32::from_bits((was >> 32) as u32),
        f32::from_bits(was as u32),
    );
    if was != u64::MAX && (clock - read).abs() < 30.0 {
        return h;
    }
    let h = local_hour();
    AT.store(
        (u64::from(clock.to_bits()) << 32) | u64::from(h.to_bits()),
        Relaxed,
    );
    h
}

/// The local time of day, in hours.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn local_hour() -> f32 {
    // T35: the bug recording's clock, in the zone it was made in
    if let Some(h) = crate::bug_record::local_hour() {
        return h;
    }
    let now = jiff::ZonedDateTime::now();
    now.hour() as f32 + now.minute() as f32 / 60.0
}

#[cfg(target_arch = "wasm32")]
pub(super) fn local_hour() -> f32 {
    let now = js_sys::Date::new_0();
    now.get_hours() as f32 + now.get_minutes() as f32 / 60.0
}

/// Sky top, sky low and the photo's wash for the hour: morning blue, midday bright, sunset orange, night navy.
pub(super) fn time_of_day(h: f32) -> ([f32; 3], [f32; 3], f32) {
    match h as u32 {
        5..=10 => ([60.0, 95.0, 128.0], [120.0, 115.0, 90.0], 60.0),
        11..=16 => ([50.0, 90.0, 128.0], [110.0, 125.0, 128.0], 40.0),
        17..=19 => ([125.0, 75.0, 30.0], [60.0, 30.0, 70.0], 75.0),
        _ => ([10.0, 15.0, 40.0], [40.0, 30.0, 70.0], 90.0),
    }
}
