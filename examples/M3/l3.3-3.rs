let original = String::from("lidar");
let duplicate = original.clone();
let view: &str = &original;
let second_view = view;
println!("{:p}", original.as_ptr());
println!("{:p}", duplicate.as_ptr());
println!("{:p}", second_view.as_ptr());
