use std::io;

pub fn run() {
    println!(
        "
Bienvenue sur notre calculatrice
Veuillez entrer votre  nombre:
        "
    );
    let mut nbr1 = String::new();
    let mut nbr2 = String::new();
    io::stdin()
        .read_line(&mut nbr1)
        .expect("impossible de lire votre nombre");
    println!("entrez le deuxieme nombre");
    io::stdin()
        .read_line(&mut nbr2)
        .expect("impossible de lire ce que vous avez entre ");
    let nbr1: i32 = nbr1
        .trim()
        .parse()
        .expect("impossible de le convertir, veuillez entrer un vrai nombre");
    let nbr2: i32 = nbr2
        .trim()
        .parse()
        .expect("impossible de le convertir, veuillez entrer un vrai nombre");
    if nbr2 == 0 {
        println!("Erreur : division par zéro impossible.");
        return;
    }

    let div: (i32, f64) = division(nbr1, nbr2);
    println!(
        "
Addition:{}
Soustraction:{}
Multiplication:{}
Divison: en entier ->{} ; en float -> {}
Modulo:{}
        ",
        addition(nbr1, nbr2),
        soustraction(nbr1, nbr2),
        multiplication(nbr1, nbr2),
        div.0,
        div.1,
        modulo(nbr1, nbr2)
    );
}

fn addition(nb1: i32, nb2: i32) -> i32 {
    nb1 + nb2
}

fn soustraction(nb1: i32, nb2: i32) -> i32 {
    nb1 - nb2
}

fn multiplication(nb1: i32, nb2: i32) -> i32 {
    nb1 * nb2
}

fn division(nb1: i32, nb2: i32) -> (i32, f64) {
    let res1: i32 = nb1 / nb2;
    let nb1: f64 = nb1 as f64;
    let nb2: f64 = nb2 as f64;
    let res2: f64 = nb1 / nb2;

    (res1, res2)
}

fn modulo(nb1: i32, nb2: i32) -> i32 {
    nb1 % nb2
}
