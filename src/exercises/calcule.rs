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
        .expect("impossible de lire votre nombre");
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
    } else if nbr2 < 0 {
        println!("Attention : Il est preferable que le deuxieme nombre soit positif .");
    }
    println!(
        "
Addition:{}
Soustraction:{}
Multiplication:{}
Divison:{}
Modulo:{}
        ",
        addition(nbr1, nbr2),
        soustraction(nbr1, nbr2),
        multiplication(nbr1, nbr2),
        division(nbr1, nbr2),
        modulo(nbr1, nbr2)
    );
}

pub fn addition(nb1: i32, nb2: i32) -> i32 {
    nb1 + nb2
}

pub fn soustraction(nb1: i32, nb2: i32) -> i32 {
    nb1 - nb2
}

pub fn multiplication(nb1: i32, nb2: i32) -> i32 {
    nb1 * nb2
}

pub fn division(nb1: i32, nb2: i32) -> i32 {
    nb1 / nb2
}

pub fn modulo(nb1: i32, nb2: i32) -> i32 {
    nb1 % nb2
}
