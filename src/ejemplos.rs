 fn main() {
	let entero: i32 = 42;
	let flotante: f64 = 3.14;
	let booleano: bool = true;
	let caracter: char = 'a';
	let tupla: (i32, f64, char) = (42, 3.14, 'a');
	let array: [i32; 3] = [1, 2, 3];
	println!("Entero: {}", entero);
    	println!("Flotante: {}", flotante);
    	println!("Booleano: {}", booleano);
    	println!("Caracter: {}", caracter);
    	println!("Tupla: {:?}", tupla);
    	println!("Array: {:?}", array);
}
