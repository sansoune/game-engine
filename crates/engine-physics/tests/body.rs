use engine_math::{Quat, Vec3};
use engine_physics::Body;

const DT: f32 = 1.0 / 240.0;
const G: Vec3 = Vec3::new(0.0, -9.81, 0.0);

fn crate_box() -> Body {
    Body::new_box(Vec3::new(0.5, 0.25, 0.1), 2.0, Vec3::ZERO)
}

#[test]
fn free_fall_matches_semi_implicit_closed_form() {
    // v_n = -g n dt, y_n = -g dt² n(n+1)/2 for semi-implicit Euler.
    let mut b = crate_box();
    let n = 240u32;
    for _ in 0..n {
        b.integrate(DT, G);
    }
    let nf = n as f32;
    let expected = -9.81 * DT * DT * nf * (nf + 1.0) / 2.0;
    assert!((b.position.y - expected).abs() < 1e-3);
    assert!((b.linear_velocity.y + 9.81).abs() < 1e-3);
}

#[test]
fn static_body_never_moves() {
    let mut b = Body::new_static_box(
        Vec3::new(1.0, 1.0, 1.0),
        Vec3::new(1.0, 2.0, 3.0),
        Quat::IDENTITY,
    );
    for _ in 0..1000 {
        b.integrate(DT, G);
    }
    assert_eq!(b.position, Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(b.rotation, Quat::IDENTITY);
}

#[test]
fn spin_about_principal_axis_is_steady() {
    let mut b = crate_box();
    b.angular_velocity = Vec3::new(3.0, 0.0, 0.0);
    for _ in 0..240 {
        b.integrate(DT, Vec3::ZERO);
    }
    // Still spinning at 3 rad/s about x...
    assert!((b.angular_velocity - Vec3::new(3.0, 0.0, 0.0)).length() < 1e-3);
    // ...and 1 s later the body y axis has turned by 3 rad: (0, cos 3, sin 3).
    let y = b.rotation.rotate(Vec3::new(0.0, 1.0, 0.0));
    let expected = Vec3::new(0.0, 3.0_f32.cos(), 3.0_f32.sin());
    assert!((y - expected).length() < 1e-3);
}

#[test]
fn rotation_stays_unit_length() {
    let mut b = crate_box();
    b.angular_velocity = Vec3::new(0.1, 5.0, 0.1); // intermediate axis: tumbles
    for _ in 0..100_000 {
        b.integrate(DT, Vec3::ZERO);
    }
    assert!((b.rotation.length_squared() - 1.0).abs() < 1e-5);
}

#[test]
fn tumbling_energy_does_not_blow_up() {
    let mut b = crate_box();
    b.angular_velocity = Vec3::new(0.1, 5.0, 0.1);
    let e0 = b.rotational_energy();
    for _ in 0..2400 {
        b.integrate(DT, Vec3::ZERO);
    }
    let e1 = b.rotational_energy();
    assert!(e1.is_finite());
    assert!(e1 <= e0 * 1.01, "energy grew: {e0} -> {e1}");
    assert!(e1 >= e0 * 0.9, "energy bled away: {e0} -> {e1}");
}

#[test]
fn identical_runs_are_bit_identical() {
    fn run() -> [u32; 7] {
        let mut b = crate_box();
        b.linear_velocity = Vec3::new(1.0, 4.0, -2.0);
        b.angular_velocity = Vec3::new(0.3, 2.0, 0.7);
        for _ in 0..2400 {
            b.integrate(DT, G);
        }
        [
            b.position.x.to_bits(),
            b.position.y.to_bits(),
            b.position.z.to_bits(),
            b.rotation.x.to_bits(),
            b.rotation.y.to_bits(),
            b.rotation.z.to_bits(),
            b.rotation.w.to_bits(),
        ]
    }
    let (a, b) = (run(), run());
    assert_eq!(a, b);
    println!("state bits: {a:08x?}"); // compare WSL vs Windows with --nocapture
}
