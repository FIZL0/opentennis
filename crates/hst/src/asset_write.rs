//! B1037: write a field of an asset only when its value changes. `Assets::get_mut` marks the asset changed even when
//! nothing is written, and a changed material re-makes its uniform buffer and bind group: the sky's clouds set their
//! colour every frame (52 materials), so on handhelds that was 52 buffer and bind-group rebuilds a frame for nothing.

use bevy::prelude::*;

/// Set the asset `id`'s field to `value` through `write` if `read` gives a different value; `true` when it wrote.
/// A missing asset is left alone.
pub fn write_if_changed<A: Asset, V: PartialEq>(
    assets: &mut Assets<A>,
    id: impl Into<AssetId<A>>,
    value: V,
    read: impl FnOnce(&A) -> V,
    write: impl FnOnce(&mut A, V),
) -> bool {
    let id = id.into();
    if assets.get(id).is_none_or(|a| read(a) == value) {
        return false;
    }
    assets.get_mut(id).map(|mut a| write(&mut a, value)).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::asset::AssetPlugin;

    #[derive(Asset, TypePath)]
    struct Tint(Vec4);

    #[derive(Resource, Default)]
    struct Modified(usize);

    fn count(mut events: MessageReader<AssetEvent<Tint>>, mut n: ResMut<Modified>) {
        n.0 += events.read().filter(|e| matches!(e, AssetEvent::Modified { .. })).count();
    }

    /// An app with one `Tint` asset; `frame` runs each update with its handle.
    fn app(frame: impl Fn(&mut Assets<Tint>, &Handle<Tint>) + Send + Sync + 'static) -> (App, Handle<Tint>) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default())).init_asset::<Tint>().init_resource::<Modified>();
        let h = app.world_mut().resource_mut::<Assets<Tint>>().add(Tint(Vec4::ONE));
        let h2 = h.clone();
        app.add_systems(Update, move |mut a: ResMut<Assets<Tint>>| frame(&mut a, &h2)).add_systems(PostUpdate, count);
        app.update();
        app.world_mut().resource_mut::<Modified>().0 = 0;
        (app, h)
    }

    #[test]
    fn the_same_value_marks_nothing_changed() {
        let (mut app, _h) = app(|a, h| {
            assert!(!write_if_changed(a, h, Vec4::ONE, |t| t.0, |t, v| t.0 = v));
        });
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(app.world().resource::<Modified>().0, 0);
    }

    #[test]
    fn a_new_value_is_written_once() {
        let (mut app, h) = app(|a, h| {
            write_if_changed(a, h, Vec4::splat(0.5), |t| t.0, |t, v| t.0 = v);
        });
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(app.world().resource::<Modified>().0, 1);
        assert_eq!(app.world().resource::<Assets<Tint>>().get(&h).unwrap().0, Vec4::splat(0.5));
    }

    #[test]
    fn get_mut_alone_marks_it_changed_every_frame() {
        // what `clouds` did before: the same colour through `get_mut`, a change each frame
        let (mut app, _h) = app(|a, h| {
            a.get_mut(h).unwrap().0 = Vec4::ONE;
        });
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(app.world().resource::<Modified>().0, 3);
    }
}
