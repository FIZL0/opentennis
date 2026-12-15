//! The draw system: the menu's quads into the pool.
use super::*;

/// A frame with more quads than the pool has slots (a tall window shows more of the roster, and a popup over it
/// draws last) gets more, under the same parent before its other children, so the tail shows from the next frame
/// instead of being cut off.
pub(super) fn grow(commands: &mut Commands, parents: &Query<&ChildOf, With<Slot>>, want: usize) {
    let have = parents.iter().len();
    let Some(root) = parents.iter().next().map(ChildOf::parent).filter(|_| want > have) else { return };
    let more: Vec<Entity> = (have..want + 256)
        .map(|i| commands.spawn((Slot(i), crate::ui_pool::quad(), BorderColor::default(), super::super::widescreen::Bleed { order: i as i32, on: false })).id())
        .collect();
    commands.entity(root).insert_children(have, &more);
}

pub(super) fn draw(
    menu: Res<Menu>,
    art: Option<Res<Art>>,
    bind: Res<Bindings>,
    gamepads: Query<(Entity, &Gamepad, Option<&Name>)>,
    window: Query<&Window, With<PrimaryWindow>>,
    time: Res<Time>,
    mut ticker: ResMut<Ticker>,
    mut slide: ResMut<slide::Slide>,
    mut q: Query<(&Slot, &mut ImageNode, &mut Node, &mut Visibility, &mut UiTransform, &mut BorderColor, &mut super::super::widescreen::Bleed)>,
    cursor: Option<Res<cursor::Cursor>>,
    icons: Res<Icons>,
    shelf: Res<mods_screen::Shelf>,
    mut hits: ResMut<pointer::Hits>,
    images: Res<Assets<Image>>,
    (buttons, umpire_pics, court_pics, logo, name_art, grade_art): (Option<Res<legend::Buttons>>, Option<Res<umpire_mods::Pics>>, Option<Res<court_mods::Pics>>, Option<Res<splash::Logo>>, Option<Res<names::NameArt>>, Option<Res<roster::GradeArt>>),
    (mut commands, parents, backdrops, soft, ui_icon_art): (Commands, Query<&ChildOf, With<Slot>>, Option<Res<backdrop::Backdrops>>, Option<Res<soft_backdrop::SoftCourts>>, Option<Res<ui_icons::UiIconArt>>),
) {
    let Some(art) = art else { return };
    let mut pads: Vec<_> = gamepads.iter().filter(|(_, g, _)| controls::readable(g)).map(|(e, _, _)| e).collect();
    pads.sort();
    // B405: the on-screen pad (web/touch.js, `touch_pad.rs`) is the home screen's Touch seat, not a controller
    let controllers = controllers(gamepads.iter().filter(|(_, g, _)| controls::readable(g)).map(|(_, _, n)| n.map(|n| n.as_str())));
    // the original's menu hand wags in place (`cursor.rs`), it doesn't swing out and back as the pause menu's
    let hand_x = 0.0;
    // the description ticker counts the original's 60 Hz frames from its text's change
    ticker.1 += time.delta_secs() * 60.0;
    // B1115: the row a tap (or ✕) left home by, which the zoom and title tab come out of
    slide.chose(clubhouse::opener_tile(&menu));
    // B813: a page opened from a Clubhouse tile reads the tile's name on its title tab
    let label = slide.label(slide::Page::of(&menu));
    // F53: a page a Clubhouse mode tile opened says who's playing on its title band (F56: the pages after it too)
    let chip = menu.page_chip(label);
    let d = title_bar::labelled(label, || title_bar::chipped(chip, || drawn(&menu, &art.2, &bind, &pads, controllers, hand_x)));
    *hits = pointer::Hits(d.hits, d.outside);
    let (quads, said) = (d.out, d.said);
    // the text flies in when a page opens, not on every new selection or status line
    let page = Some((menu.screen, menu.add.page));
    if page != ticker.2 {
        *ticker = Ticker(said, 0.0, page);
    } else {
        ticker.0 = said;
    }
    // concept: the local strip focused is the select itself, no slide; F47: Continue's page over the main screen moves
    // as a page of its own; out of a Clubhouse tile, the zoom
    let page = slide::Page::of(&menu);
    slide.set_view(menu.grid.view);
    let quads = slide.flow(page, clubhouse::chosen_tile(&menu), quads, time.delta_secs() * 60.0);
    grow(&mut commands, &parents, quads.len());
    let scale = window.single().map_or(1.0, super::super::widescreen::unit_px) * super::super::widescreen::menu_scale();
    let (share, vshare) = super::super::widescreen::window_menu_shares(&window);
    // the quads' parent (the view) in physical pixels
    let px = window.single().map_or(Vec2::ZERO, |w| super::super::widescreen::view_size(w) * w.scale_factor());
    let window_size = window.single().map_or(Vec2::ONE, |w| Vec2::new(w.width(), w.height()));
    for (Slot(i), mut img, mut node, mut vis, mut turn, mut rim, mut bleed) in &mut q {
        let Some(quad) = quads.get(*i).filter(|q| !matches!(q.tex, Tex::Preview(_))) else {
            *vis = Visibility::Hidden;
            continue;
        };
        img.image = match quad.tex {
            Tex::Solid => art.0[0].clone(),
            Tex::Font => art.0[1].clone(),
            // Z21: always there (`cursor::setup` at Startup, from the disc the game can't start without), so no
            // `hsm_yubi` standing in for it
            Tex::Cursor => match &cursor {
                Some(c) => c.image.clone(),
                None => {
                    *vis = Visibility::Hidden;
                    continue;
                }
            },
            Tex::Sheet(k) => art.0[2 + k].clone(),
            Tex::Logo => match &logo {
                Some(l) => l.0.clone(),
                None => {
                    *vis = Visibility::Hidden;
                    continue;
                }
            },
            Tex::Grades => match &grade_art {
                Some(g) => g.0.clone(),
                None => {
                    *vis = Visibility::Hidden;
                    continue;
                }
            },
            Tex::UiIcons => match &ui_icon_art {
                Some(a) => a.0.clone(),
                None => {
                    *vis = Visibility::Hidden;
                    continue;
                }
            },
            Tex::Backdrop(b) => match backdrops.as_ref().and_then(|s| s.get(b)) {
                Some(h) => h,
                None => {
                    *vis = Visibility::Hidden;
                    continue;
                }
            },
            Tex::Preview(_) => continue,
            Tex::Soft(k) => match soft.as_ref().and_then(|s| s.pictures.get(k).cloned()) {
                Some(h) => h,
                None => {
                    *vis = Visibility::Hidden;
                    continue;
                }
            },
            Tex::Icon(w) => match (icons.0.get(&w), w) {
                (Some(h), _) => h.clone(),
                (None, Who::Disc(_)) => art.0[2 + FACES].clone(),
                (None, Who::Mod(_)) => {
                    *vis = Visibility::Hidden;
                    continue;
                }
            },
            Tex::Cover(w) if icons.0.contains_key(&w) => art.0[0].clone(),
            Tex::Cover(_) => {
                *vis = Visibility::Hidden;
                continue;
            }
            // B1070: a face in its costume
            Tex::Worn(w, k) => match if k == 0 { icons.0.get(&w) } else { icons.1.get(&(w, k)) } {
                Some(h) => h.clone(),
                None => {
                    *vis = Visibility::Hidden;
                    continue;
                }
            },
            Tex::Face(w) => match icons.0.get(&w) {
                Some(h) => h.clone(),
                None => {
                    *vis = Visibility::Hidden;
                    continue;
                }
            },
            Tex::Shelf => match &shelf.shown {
                Some(h) => h.clone(),
                None => {
                    *vis = Visibility::Hidden;
                    continue;
                }
            },
            Tex::Thumb(k) => match shelf.thumbs.get(k as usize).cloned().flatten() {
                Some(h) => h,
                None => {
                    *vis = Visibility::Hidden;
                    continue;
                }
            },
            Tex::Button(s) => match buttons.as_ref().and_then(|b| b.0.get(&s)) {
                Some((h, _)) => h.clone(),
                None => {
                    *vis = Visibility::Hidden;
                    continue;
                }
            },
            Tex::Glyph(s, i) => match buttons.as_ref().and_then(|b| b.1.get(&(s, i))) {
                Some((h, _)) => h.clone(),
                None => {
                    *vis = Visibility::Hidden;
                    continue;
                }
            },
            Tex::Umpire(k) => match umpire_pics.as_ref().and_then(|p| p.handles.get(k).cloned().flatten()) {
                Some(h) => h,
                None => {
                    *vis = Visibility::Hidden;
                    continue;
                }
            },
            Tex::CourtMod(k) => match court_pics.as_ref().and_then(|p| p.handles.get(k).cloned().flatten()) {
                Some(h) => h,
                None => {
                    *vis = Visibility::Hidden;
                    continue;
                }
            },
            Tex::Name(p) => match name_art.as_ref().and_then(|a| a.0.get(p).cloned().flatten()) {
                Some((_, h)) => h,
                None => {
                    *vis = Visibility::Hidden;
                    continue;
                }
            },
        };
        let [u, v, w, h] = quad.src;
        img.rect = (quad.tex != Tex::Solid && quad.tex != Tex::Shelf && !matches!(quad.tex, Tex::Button(_) | Tex::Glyph(..) | Tex::Thumb(_) | Tex::Name(_)) && !matches!(quad.tex, Tex::Icon(w) if icons.0.contains_key(&w)) && !matches!(quad.tex, Tex::Face(_) | Tex::Worn(..) | Tex::Cover(_)) && (quad.tex != Tex::Cursor || cursor.is_none())).then(|| Rect::new(u, v, u + w, v + h));
        // a face's source is out of 64 whatever the icon's size (a part of it: the Mods tiles' square crop)
        if matches!(quad.tex, Tex::Face(_)) && [u, v, w, h] != [0.0, 0.0, 64.0, 64.0] {
            let k = images.get(&img.image).map_or(1.0, |i| i.width() as f32 / 64.0);
            img.rect = Some(Rect::new(u * k, v * k, (u + w) * k, (v + h) * k));
        }
        // M5d: a tile picture's source is a share of it (0..1): a part of it (a pack's before/after halves)
        if matches!(quad.tex, Tex::Thumb(_)) && [u, v, w, h] != [0.0, 0.0, 1.0, 1.0]
            && let Some(s) = images.get(&img.image).map(|i| i.size().as_vec2())
        {
            img.rect = Some(Rect::new(u * s.x, v * s.y, (u + w) * s.x, (v + h) * s.y));
        }
        // an icon with its own image ignores `src`, but a tile cut at the grid's foot (roster `cut`) keeps its top part,
        // not the whole face squeezed
        // ponytail: icons are square, so the cut is src's height over its width; a real src mapping if one isn't
        if matches!(quad.tex, Tex::Icon(w) if icons.0.contains_key(&w)) && h < w
            && let Some(size) = images.get(&img.image).map(|i| i.size().as_vec2())
        {
            img.rect = Some(Rect::new(0.0, 0.0, size.x, size.y * h / w));
        }
        img.image_mode = if quad.tile { NodeImageMode::Tiled { tile_x: true, tile_y: true, stretch_value: scale / super::super::menu_art::wall_k() } } else { NodeImageMode::Stretch };
        let [r, g, b] = quad.rgb.map(|c| c / 128.0);
        img.color = Color::srgba(r, g, b, quad.alpha / 128.0);
        // B646a: the letter sheet is two channels, which the UI shader takes apart for a node flagged so
        if quad.tex == Tex::Font {
            img.color = crate::hud_gamma::letters(img.color);
        }
        let [mut x, mut y, mut w, mut h] = quad.dst;
        if quad.tex == Tex::Cursor && cursor.is_some() {
            // the hand's image covers `PAD` times its quad, around the same centre (B146)
            (x, y, w, h) = (x - w * (cursor::PAD - 1.0) / 2.0, y - h * (cursor::PAD - 1.0) / 2.0, w * cursor::PAD, h * cursor::PAD);
        }
        let (left, width) = super::super::widescreen::place(x, w, share, quad.anchor);
        let (top, height) = super::super::widescreen::vplace_in(y, h, vshare, quad.anchor);
        // edges on whole physical pixels: abutting quads (a box's nine slices) computed apart could round to either
        // side of an edge on a half pixel and leave a one-pixel seam showing what's behind
        // B813: a turned solid quad (a title tab's slanted sides) isn't snapped (its edges don't lie on the pixel grid,
        // and its layers snapped apart step against each other), and grows a clear pixel all round that its fill's edge
        // is smoothed into (the UI shader smooths an edge only inside the node)
        let turned = quad.angle != 0.0 && quad.tex == Tex::Solid && quad.rim == 0.0 && px.x > 0.0 && px.y > 0.0;
        let [(left, width), (top, height)] = if turned {
            let (ax, ay) = (100.0 / px.x, 100.0 / px.y);
            [(left - ax, width + 2.0 * ax), (top - ay, height + 2.0 * ay)]
        } else {
            [(left, width, px.x), (top, height, px.y)].map(|(a, len, p)| snap(a, len, p))
        };
        // B623: a wall, bar or backdrop on the view's edge carries on to the picture's, under the notch and the home
        // indicator (not text or icons, which would stretch)
        // B924: or a backdrop drawn past the view out to the window's edges (`safe_reach`), copied there as it is
        let wall = (quad.anchor == Anchor::Span || safe_reach::past_view(quad.dst, menu.grid.view, menu.grid.reach.window)) && quad.angle == 0.0 && quad.rim == 0.0 && quad.round == [0.0; 4] && matches!(quad.tex, Tex::Solid | Tex::Sheet(_) | Tex::CourtMod(_) | Tex::Soft(_) | Tex::Backdrop(_));
        let [left, top, width, height] = if wall { super::super::widescreen::bleed_out([left, top, width, height], window_size) } else { [left, top, width, height] };
        if bleed.on != wall {
            bleed.on = wall;
        }
        node.left = Val::Percent(left);
        node.top = Val::Percent(top);
        node.width = Val::Percent(width);
        node.height = Val::Percent(height);
        turn.rotation = Rot2::radians(quad.angle);
        // the corners: units to logical pixels at the quad's placed width
        let k = window.single().map_or(0.0, |win| width / 100.0 * super::super::widescreen::view_size(win).x / quad.dst[2].max(1e-3));
        // B813: a turned quad's clear pixel round it (logical pixels), its corners grown by it
        let aa = if turned { window.single().map_or(0.0, |w| 1.0 / w.scale_factor()) } else { 0.0 };
        let [tl, tr, br, bl] = quad.round.map(|r| Val::Px(r * k + if r > 0.0 { aa } else { 0.0 }));
        node.border_radius = BorderRadius::new(tl, tr, br, bl);
        // an outline: the node's own border (a true rounded stroke) in the quad's colour, the image clear
        node.border = UiRect::all(Val::Px(quad.rim * k + aa));
        if turned {
            *rim = BorderColor::all(Color::NONE);
        }
        if quad.rim > 0.0 {
            *rim = BorderColor::all(img.color);
            img.color = Color::NONE;
        }
        *vis = Visibility::Inherited;
    }
}

/// A quad's `start, len` (percent of a `p`-pixel parent) with both edges rounded to whole pixels, each edge from its
/// own position so two quads sharing an edge share its pixel. `p` 0: as given.
pub(super) fn snap(start: f32, len: f32, p: f32) -> (f32, f32) {
    if p <= 0.0 {
        return (start, len);
    }
    let edge = |e: f32| (e / 100.0 * p).round() / p * 100.0;
    let a = edge(start);
    (a, edge(start + len) - a)
}

