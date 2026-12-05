fn main() {
    let mut v: Vec<String> = Vec::new();
    for arg in std::env::args().skip(1) {
        v.push(arg);
    }
    
    v.sort();

    for arg in &v {
        println!("{}", arg);
    }
}
