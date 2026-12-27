let mut a=[2,5,9];
let x=&mut a[0];
let y=&mut a[2];
*x += *y; // Erreur volontaire
