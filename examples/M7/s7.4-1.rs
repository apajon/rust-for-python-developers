fn kinds(old:bool,new:bool)->Vec<Kind> {
    let mut out=vec![Kind::Update];
    if old!=new {
        out.push(Kind::Change);
        out.push(if new { Kind::Rise } else { Kind::Fall });
    }
    out
}
// Remplacer Event de 7.3 et adapter ses closures.
struct Event { old:bool, new:bool, kind:Kind }
fn set(value:&mut bool,new:bool,bus:&mut Bus) {
    let old=*value;
    *value=new;
    for kind in kinds(old,new) {
        bus.emit(&Event { old,new,kind });
    }
}
