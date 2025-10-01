fn main() {
    // 1. Sintaxis básica
    println!("--- Ejemplo 1: Sintaxis básica ---");
    let nombre_variable = 10;
    println!("nombre_variable = {}", nombre_variable);
    println!();

    // 2. Inmutabilidad
    println!("--- Ejemplo 2: Inmutabilidad ---");
    let x = 5;
    println!("x = {}", x);
    // x = 10; // ❌ Esto daría error si lo descomentas
    println!();

    // 3. Mutabilidad
    println!("--- Ejemplo 3: Mutabilidad ---");
    let mut y = 10;
    println!("y inicial = {}", y);
    y = 20;
    println!("y modificado = {}", y);
    println!();

    // 4. Especificación de tipo
    println!("--- Ejemplo 4: Especificación de tipo ---");
    let z: i8 = 42;
    println!("z = {}", z);
    println!();

    // 5. Sombrado (Shadowing)
    println!("--- Ejemplo 5: Sombrado (Shadowing) ---");
    let x = 5;
    println!("x = {}", x);

    let x = x + 1;
    println!("x después de x + 1 = {}", x);

    let x = "Hola";
    println!("x ahora es un string: {}", x);
    println!();

    // 6. Constantes
    println!("--- Ejemplo 6: Constantes ---");
    const PI: f64 = 3.1416;
    println!("El valor de PI es {}", PI);
    println!();
}

