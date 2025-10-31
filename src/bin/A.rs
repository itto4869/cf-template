use {{crate_name}}::io::Scanner;

fn main() {
    let mut sc = Scanner::new();
    // 例: n を読んで、配列 a を読む
    let n: usize = sc.next();
    let mut sum: i64 = 0;
    for _ in 0..n {
        let x: i64 = sc.next();
        sum += x;
    }
    println!("{}", sum);
}