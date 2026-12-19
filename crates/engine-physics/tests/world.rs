use engine_math::{Quat, Vec3};
use engine_physics::{Body, BodyHandle, ContactEventKind, World};

const DT: f32 = 1.0 / 240.0;

fn ground(w: &mut World) -> BodyHandle {
    // Top surface at y = 0.
    w.add_body(Body::new_static_box(
        Vec3::new(20.0, 0.5, 20.0),
        Vec3::new(0.0, -0.5, 0.0),
        Quat::IDENTITY,
    ))
}

fn cube(w: &mut World, y: f32) -> BodyHandle {
    w.add_body(Body::new_box(
        Vec3::new(0.5, 0.5, 0.5),
        10.0,
        Vec3::new(0.0, y, 0.0),
    ))
}

fn run(w: &mut World, seconds: f32) {
    for _ in 0..(seconds * 240.0) as u32 {
        w.step(DT);
    }
}

#[test]
fn dropped_box_comes_to_rest_on_the_ground() {
    let mut w = World::default();
    ground(&mut w);
    let h = cube(&mut w, 1.0);
    run(&mut w, 3.0);
    let b = w.body(h).unwrap();
    assert!((b.position.y - 0.5).abs() < 0.02, "y = {}", b.position.y);
    assert!(
        b.linear_velocity.length() < 0.05,
        "v = {:?}",
        b.linear_velocity
    );
    assert!(
        b.angular_velocity.length() < 0.05,
        "w = {:?}",
        b.angular_velocity
    );
}

#[test]
fn friction_stops_a_sliding_box_where_coulomb_says() {
    // mu = 0.5, v0 = 3 m/s  =>  stops after v0² / (2 mu g) ≈ 0.917 m.
    let mut w = World::default();
    ground(&mut w);
    let h = cube(&mut w, 0.5);
    w.body_mut(h).unwrap().linear_velocity = Vec3::new(3.0, 0.0, 0.0);
    run(&mut w, 2.0);
    let b = w.body(h).unwrap();
    assert!(
        b.linear_velocity.x.abs() < 0.01,
        "vx = {}",
        b.linear_velocity.x
    );
    assert!(
        b.position.x > 0.85 && b.position.x < 0.98,
        "x = {}",
        b.position.x
    );
}

#[test]
fn restitution_sets_the_bounce_height() {
    // Dropped 2 m with e = 0.8  =>  rises about e² * 2 = 1.28 m above rest height.
    let mut w = World::default();
    ground(&mut w);
    let h = cube(&mut w, 2.5);
    w.body_mut(h).unwrap().restitution = 0.8;
    let mut peak = 0.0_f32;
    for _ in 0..(1.5 * 240.0) as u32 {
        w.step(DT);
        let b = w.body(h).unwrap();
        if b.linear_velocity.y > 0.0 {
            peak = peak.max(b.position.y);
        }
    }
    assert!(peak > 1.4 && peak < 2.0, "peak = {peak}");
}

#[test]
fn layer_masks_disable_collisions() {
    let mut w = World::default();
    ground(&mut w);
    let h = cube(&mut w, 0.45); // overlapping the ground
    w.step(DT);
    assert!(!w.contacts().is_empty());

    w.body_mut(h).unwrap().mask = 0;
    w.step(DT);
    assert!(w.contacts().is_empty());
}

#[test]
fn resting_contact_reports_one_begin_and_no_end() {
    let mut w = World::default();
    let g = ground(&mut w);
    let h = cube(&mut w, 0.9);
    let (mut begins, mut ends) = (0, 0);
    for _ in 0..480 {
        w.step(DT);
        for e in w.events() {
            assert_eq!((e.a, e.b), (g, h));
            match e.kind {
                ContactEventKind::Begin => begins += 1,
                ContactEventKind::End => ends += 1,
            }
        }
    }
    assert_eq!((begins, ends), (1, 0));
}

#[test]
fn stale_handles_are_rejected_after_slot_reuse() {
    let mut w = World::default();
    let old = cube(&mut w, 1.0);
    assert!(w.remove_body(old).is_some());
    assert!(w.body(old).is_none());

    let new = cube(&mut w, 2.0); // reuses the slot
    assert_ne!(old, new);
    assert!(w.body(old).is_none());
    assert_eq!(w.body(new).unwrap().position.y, 2.0);
    assert_eq!(BodyHandle::from_bits(new.to_bits()), new);
}

#[test]
fn world_raycast_finds_the_closest_body_and_respects_layers() {
    let mut w = World::default();
    let g = ground(&mut w);
    let (hit_body, hit) = w
        .raycast(
            Vec3::new(0.0, 5.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
            100.0,
            u32::MAX,
        )
        .unwrap();
    assert_eq!(hit_body, g);
    assert!((hit.t - 5.0).abs() < 1e-5);
    assert!((hit.normal - Vec3::new(0.0, 1.0, 0.0)).length() < 1e-6);
    assert!(
        w.raycast(
            Vec3::new(0.0, 5.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
            100.0,
            0
        )
        .is_none()
    );
}

fn tumble_run() -> [u32; 7] {
    let mut w = World::default();
    for i in 0..3 {
        let h = (i as f32 + 1.0) * 0.1;
        w.add_body(Body::new_static_box(
            Vec3::new(0.15, h, 1.0),
            Vec3::new((i as f32 + 0.5) * 0.3, h, 0.0),
            Quat::IDENTITY,
        ));
    }
    let b = w.add_body(Body::new_box(
        Vec3::new(0.2, 0.1, 0.1),
        2.0,
        Vec3::new(0.5, 1.0, 0.0),
    ));
    {
        let body = w.body_mut(b).unwrap();
        body.angular_velocity = Vec3::new(1.0, 3.0, 0.5);
        body.linear_velocity = Vec3::new(0.5, 0.0, 0.0);
    }
    for _ in 0..600 {
        w.step(DT);
    }
    let p = w.body(b).unwrap();
    [
        p.position.x.to_bits(),
        p.position.y.to_bits(),
        p.position.z.to_bits(),
        p.rotation.x.to_bits(),
        p.rotation.y.to_bits(),
        p.rotation.z.to_bits(),
        p.rotation.w.to_bits(),
    ]
}

#[test]
fn tumbling_on_stairs_is_bit_identical_between_runs() {
    let (a, b) = (tumble_run(), tumble_run());
    assert_eq!(a, b);
    println!("tumble bits: {a:08x?}"); // compare WSL vs Windows with --nocapture
}
