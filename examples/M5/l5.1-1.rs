fn positive(x:i32)->Result<u32,&'static str> {
    match u32::try_from(x) {
        Ok(n)=>Ok(n),
        Err(_)=>Err("negative"),
    }
}
