fn index(s:&str)->Result<usize,&'static str> {
    let n=s.trim().parse::<usize>().map_err(|_| "indice")?;
    Ok(n)
}
