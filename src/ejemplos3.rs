#[derive(Debug)]
struct Punto {
    x: i32,
    y: i32,
}

fn main() {
    // 1. {} vs {:?}
    println!("--- Ejemplo 1: {{}} vs {{:?}} ---");
    let x = 42;
    println!("El valor es: {}", x); // usando {}
    println!("El valor con Debug: {:?}", x); // usando {:?}
    println!();

    // 2. Tuplas y {:?}
    println!("--- Ejemplo 2: Tuplas con {{:?}} ---");
    let tupla = (1, 2.5, 'a');
    println!("La tupla es: {:?}", tupla); // imprime toda la tupla
    println!(
        "Tupla desglosada: ({}, {}, {})",
        tupla.0, tupla.1, tupla.2
    ); // acceso por índice
    println!();

    // 3. Implementar Debug en structs
    println!("--- Ejemplo 3: Struct con #[derive(Debug)] ---");
    let p = Punto { x: 10, y: 20 };
    println!("Punto con Debug: {:?}", p);
    println!("Punto con Debug bonito: {:#?}", p); // formato bonito
    println!("Accediendo directamente -> x = {}, y = {}", p.x, p.y);
    println!();
}

