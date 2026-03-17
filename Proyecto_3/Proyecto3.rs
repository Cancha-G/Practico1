//usando match, realizar una funcion que dado el mes, devuelva la cantidad de dias que tiene ese mes. Ejemplo: febrero (2)-28
use std::io;

fn main(){
    let mut mes= String::new();
    let mut y= String::new(); 
    println!("DIAS DEL MES");
    println!("Ingresar año actual");
    io::stdin().read_line(&mut y).expect("Error y");
    println!("Ingresar el mes");
    let y: u32=y.trim().parse().expect("Error parse");
    io::stdin().read_line(&mut mes).expect("Error mes");
    let mes=mes.trim().to_uppercase();
    let mut ndias= dias(&mes.clone());
    if mes=="FEBRERO" {
      match y{
       y if y%4==0 && y%100!=0 => ndias=29,
       y if y%4==0 && y%100==0 && y%400==0 =>ndias=29,
       _=> ndias=28,
      }  
    }
    println!("El mes {} tiene {}",mes,ndias);
}
fn dias(n:&str) -> u32{
    match n{
        "ENERO" |"MARZO"| "MAYO"| "JULIO"|"AGOSTO"|"OCTUBRE"|"DICIEMBRE" => 31,
        "ABRIL" |"JUNIO"|"SEPTIEMBRE"|"NOVIEMBRE" => 30,
        "FEBRERO" => 28,
        _=> 0 ,
    }
}
