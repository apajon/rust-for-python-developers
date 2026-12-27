const LENGTHS:[f64;2]=[1.,0.7];
const MAX:[f64;2]=[180.,150.];

fn deg_to_rad(a:f64)->f64 { a.to_radians() }
fn rad_to_deg(a:f64)->f64 { a.to_degrees() }

fn prepare_joints(p:[f64;2])->([f64;2],bool) {
    let mut q=[0.;2];
    let mut changed=false;
    for i in 0..p.len() {
        let v=p[i].clamp(-MAX[i],MAX[i]);
        changed |= v!=p[i];
        q[i]=deg_to_rad(v);
    }
    (q,changed)
}

fn forward_kinematics([a,b]:[f64;2],[l,r]:[f64;2])->(f64,f64) {
    let (s,c)=a.sin_cos();
    let (t,d)=(a+b).sin_cos();
    (l*c+r*d,l*s+r*t)
}

fn jacobian([a,b]:[f64;2],[l,r]:[f64;2])->[[f64;2];2] {
    let (s,c)=a.sin_cos();
    let (t,d)=(a+b).sin_cos();
    [[-l*s-r*t,-r*t],[l*c+r*d,r*d]]
}

fn dot_2d(a:[f64;2],b:[f64;2])->f64 {
    a[0]*b[0]+a[1]*b[1]
}

fn mat_vec_2d(m:[[f64;2];2],v:[f64;2])->[f64;2] {
    [dot_2d(m[0],v),dot_2d(m[1],v)]
}

fn forward_velocity(q:[f64;2],v:[f64;2],l:[f64;2])->[f64;2] {
    mat_vec_2d(jacobian(q,l),v)
}

fn determinant_2d([[a,b],[c,d]]:[[f64;2];2])->f64 { a*d-b*c }

fn is_singular(q:[f64;2],l:[f64;2])->bool {
    determinant_2d(jacobian(q,l)).abs()<1e-6
}

fn configuration_status(s:bool,c:bool)->&'static str {
    match (s,c) {
        (true,true)=>"Singular and clamped",
        (true,false)=>"Singular",
        (false,true)=>"Clamped",
        (false,false)=>"Normal",
    }
}

// Rapport détaillé ajouté pour éviter deux parcours.
type Row = ((f64,f64), &'static str);
fn analyze_trajectory(p:[[f64;2];7],l:[f64;2])
    -> ([Row;7],f64,u32,u32) {
    let mut rows=[((0.0,0.0),"");7];
    let (mut d,mut ns,mut nc)=(0.,0,0);
    for i in 0..p.len() {
        let (q,c)=prepare_joints(p[i]);
        let s=is_singular(q,l);
        let (x,y)=forward_kinematics(q,l);
        rows[i]=((x,y),configuration_status(s,c));
        if s { ns+=1; }
        if c { nc+=1; }
        if i>0 {
            let (a,b)=rows[i-1].0;
            d+=(x-a).hypot(y-b);
        }
    }
    (rows,d,ns,nc)
}

fn main() {
    let p=[[0.,0.],[0.,30.],[15.,45.],[30.,60.],
           [45.,90.],[90.,0.],[200.,-170.]];
    let (rows,d,ns,nc)=analyze_trajectory(p,LENGTHS);
    for ((x,y),status) in rows {
        println!("{x:.4} {y:.4} {status}");
    }
    println!("{d:.4} m, {ns} singular, {nc} clamped");
    assert!((d-4.1158).abs()<0.00005);
    assert_eq!((ns,nc),(2,1));
    let q=[0.,deg_to_rad(90.)];
    let [x,y]=forward_velocity(q,[1.,0.5],LENGTHS);
    assert!((x+1.05).abs()<1e-10 && (y-1.).abs()<1e-10);
    assert!((rad_to_deg(q[1])-90.).abs()<1e-10);
    assert!(is_singular([0.,deg_to_rad(180.)],LENGTHS));
}
