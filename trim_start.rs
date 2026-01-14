//20. trim_start
fn trim_start(s: &str) -> &str {
    if s.starts_with(' ') {
        &s[1..]
    } else {
        s
    }
}

fn main() {
    let a = " vikas";
    
    println!("{}", trim_start(a));
 
}