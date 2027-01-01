use std::mem::size_of;

fn main() {
    let mut names = Vec::<String>::with_capacity(2);
    let mut tag = String::with_capacity(32);
    tag.push_str("imu");
    let reserved = tag.capacity();
    names.push(tag);
    let slots = names.capacity();
    let bytes = slots * size_of::<String>();
    println!("slots={bytes}, text={reserved}");
    names[0].clear();
    assert_eq!(names.len(), 1);
    assert_eq!(names[0].capacity(), reserved);
    names.clear();
    assert_eq!(names.len(), 0);
    assert_eq!(names.capacity(), slots);
}
