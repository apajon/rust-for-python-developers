use lab_3_3::*;
#[test]
fn copy_pose() {
    let p = Pose {
        id: 12,
        xy: [1., 2.],
    };
    let q = shift(p, -3.);
    assert_eq!(p.xy, [1., 2.]);
    assert_eq!((q.id, q.xy), (12, [-2., 2.]));
}
#[test]
fn independent() {
    let s = Sensor {
        id: 1,
        name: "A".into(),
    };
    let mut t = renamed(&s, "2");
    assert_eq!(t.name, "A2");
    t.name.clear();
    assert_eq!(s.name, "A");
    assert_eq!(t.id, s.id);
}
#[test]
fn transfer() {
    let s = Sensor {
        id: 4,
        name: "joint".into(),
    };
    let ptr = s.name.as_ptr();
    let t = handoff(s);
    assert_eq!(t.name, "joint");
    assert_eq!(t.name.as_ptr(), ptr);
}
