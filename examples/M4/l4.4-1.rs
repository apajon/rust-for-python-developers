fn read_static<S:Source<Item=bool>>(s:&S)->bool { s.read() }
fn read_dyn(s:&dyn Source<Item=bool>)->bool { s.read() }
