//1. Funcion que dado un dia de la semana, devuelve si es laboral o no (lunes-viernes)

use std::str::FromStr;
use std::io;                     //activar output e input
enum Semana{Lunes,Martes,Miercoles,Jueves,Viernes,Sabado,Domingo}
impl FromStr for Semana {                           //conjunto de codigo para convertir un string a un tipo de dato del enum Semana, con un mensaje de error en caso de no funcionar
  type Err = ();
  fn from_str(s: &str) -> Result<Self, Self::Err>{    //comando from_str (s: &str) -> Result<Self, Self::Err>) agarra el string mandado con el comando .parse() y lo compara con cada caso del enum Semana, devolviendo el caso correspondiente si encuentra una coincidencia, o un error si no la encuentra 

       match s{
        "LUNES" => Ok(Semana::Lunes),
        "MARTES" => Ok(Semana::Martes),
        "MIERCOLES" => Ok(Semana::Miercoles),
        "JUEVES" => Ok(Semana::Jueves),
        "VIERNES" => Ok(Semana::Viernes),
        "SABADO" => Ok(Semana::Sabado),
        "DOMINGO" => Ok(Semana::Domingo),
        _ => Err(()),
        
       }
  }

}

fn main(){
    let mut x = String::new();
   println!("Ingresar dia de la semana");
   io::stdin().read_line(&mut x).expect("Error");                  //Comando para Leer el input del usuario y guardarlo en la variable x, con un mensaje de error en caso de no funcionar
   let dia: Semana = x.trim().to_uppercase().parse().expect("Error");  //comando para convertir el string ingresado a un tipo de dato del enum Semana, con un mensaje de error en caso de no funcionar        .to_uppercase() convierte el string a mayusculas para que pueda ser comparado con los casos del enum Semana, y .trim() elimina cualquier espacio en blanco al inicio o al final del string
 match dia {                                                       //Comando condicional para comparar el valor del dia con cada caso del enum Semana, imprimiendo un mensaje correspondiente a cada caso
    Semana::Lunes | Semana::Martes | Semana::Miercoles | Semana::Jueves | Semana::Viernes => println!("Dia Laboral"),
    Semana::Sabado | Semana::Domingo => println!("Dia de Descanso"),
 }


}
