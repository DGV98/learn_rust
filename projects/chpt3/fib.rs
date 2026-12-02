use std::io;
fn main() {
    println!("Generating the nth fibonacci number. Type n: ");
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).expect("Oops...");

    let num: u32 = buf.trim().parse().expect("Oops...");
    let mut first = 0;
    let mut second = 1;
    if num == 0 {
        println!("The zeroeth term is: 0");
    } else if num == 1 {
        println!("The first term is: 1");
    }
    for _i in 1..num {
        let temp = second;
        second = second + first;
        first = temp;
    }
    println!("The {num}th term is: {}", second);
}
