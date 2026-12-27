fn transfer(a:&mut [i32],i:usize,j:usize) {
    assert!(i<j && j<a.len());
    let (left,right)=a.split_at_mut(j);
    let x=&mut left[i];
    let y=&mut right[0];
    *x-=1;
    *y+=1;
}
fn main() {
    let mut a=[2,5,9];
    transfer(&mut a,0,2);
    assert_eq!(a,[1,5,10]);
    assert_eq!(a.iter().sum::<i32>(),16);
}
