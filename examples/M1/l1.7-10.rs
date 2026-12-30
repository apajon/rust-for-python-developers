use lab_1_7::{LENGTHS, analyze_trajectory};
fn main() {
    let commands = [
        [0., 0.], [0., 30.], [15., 45.], [30., 60.],
        [45., 90.], [90., 0.], [200., -170.],
    ];
    let (rows, metres, singular, clamped) =
        analyze_trajectory(commands, LENGTHS);
    for i in 0..rows.len() {
        let ((x, y), status) = rows[i];
        println!("P{i}  {x:.4}  {y:.4}  {status}");
    }
    println!("{metres:.4} m, singular={singular}, clamped={clamped}");
}
