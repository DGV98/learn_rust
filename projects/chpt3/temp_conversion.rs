use std::io;

fn main() {
    loop {
        println!("What is your unit of temperature Fahrenheit (f) or Celcius (c)?");
        let mut unit = String::new();
        io::stdin()
            .read_line(&mut unit)
            .expect("Something went wrong");

        let unit = unit.trim();

        if unit == "q" {
            break;
        }

        println!("What is your current temperature as an integer:");
        let mut temp = String::new();
        io::stdin()
            .read_line(&mut temp)
            .expect("Something went wrong");

        if unit == "q" {
            break;
        }

        let temp: f32 = match temp.trim().parse() {
            Ok(v) => v,
            Err(_) => continue,
        };

        let new_temp: f32;
        if unit == "c" {
            new_temp = (temp * 1.8) + 32.0;
            println!("The temperature in F is {new_temp}");
        } else if unit == "f" {
            new_temp = (temp - 32.0) / 1.8;
            println!("The temperature in C is {new_temp}");
        }
        break;
    }
}
