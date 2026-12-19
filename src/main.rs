mod exercises;
use std::io;

fn main() {
    println!("
        ███╗   ██╗ ██████╗ ██╗   ██╗███╗   ███╗███████╗
        ████╗  ██║██╔═══██╗██║   ██║████╗ ████║██╔════╝
        ██╔██╗ ██║██║   ██║██║   ██║██╔████╔██║███████╗
        ██║╚██╗██║██║   ██║██║   ██║██║╚██╔╝██║╚════██║
        ██║ ╚████║╚██████╔╝╚██████╔╝██║ ╚═╝ ██║███████║
        ╚═╝  ╚═══╝ ╚═════╝  ╚═════╝ ╚═╝     ╚═╝╚══════╝
        
        ███████╗██╗  ██╗███████╗██████╗  ██████╗██╗ ██████╗███████╗███████╗
        ██╔════╝╚██╗██╔╝██╔════╝██╔══██╗██╔════╝██║██╔════╝██╔════╝██╔════╝
        █████╗   ╚███╔╝ █████╗  ██████╔╝██║     ██║██║     █████╗  ███████╗
        ██╔══╝   ██╔██╗ ██╔══╝  ██╔══██╗██║     ██║██║     ██╔══╝  ╚════██║
        ███████╗██╔╝ ██╗███████╗██║  ██║╚██████╗██║╚██████╗███████╗███████║
        ╚══════╝╚═╝  ╚═╝╚══════╝╚═╝  ╚═╝ ╚═════╝╚═╝ ╚═════╝╚══════╝╚══════╝

        
                         R U S T   L E A R N I N G   L A B
                              VERSION 0.1.0
        
        ════════════════════════════════════════════════════════════════════
        
                                 MENU PRINCIPAL
        
                            [1]  CALCULE
                            [2]  SERVER INFOS SIMULATION
                            [3]  PLAYER GESTION
                            [Q]  QUIT
        
        ════════════════════════════════════════════════════════════════════
        ");
    
    println!("Veuillez taper votre choix:");
    let mut choice : String = String::new();
    io::stdin()
        .read_line(&mut choice)
        .expect("unaible to read");

    if choice.trim().to_lowercase() == "q" {
        return
    }

    let choice: u8 = choice.trim().parse().expect("unable to convert choose a number or quit");

    if choice == 1 {
        exercises::calcule::run();
        return;
    }else if choice == 2 {
        exercises::system_info::info();
        return;
    }

    println!("Still not implemented")

    
}
