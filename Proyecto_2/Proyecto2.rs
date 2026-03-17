//2. Funcion para que resuelva Fibonacci
use std::io;
fn main(){
    println!("FIBONACCI");
    println!("Hasta que numero quieres calcular la serie de Fibonacci?");
    let mut n =String::new();
    io::stdin().read_line(&mut n).expect("Error");
    let n: u32 = n.trim().parse().expect("Error");
    println!("Serie de Fibonacci hasta el numero {}", n);
    for i in 0..n+1{
    println!("{}",fibonashe(i));
    }
}
fn fibonashe (n: u32) -> u32{
    match n {
        0 => 0, 1 => 1, _=> fibonashe(n-1) + fibonashe(n-2)
    }
}