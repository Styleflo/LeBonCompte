// Les imports
mod deep_first_search_one;
use deep_first_search_one::*;
mod deep_first_search_all;
use deep_first_search_all::*;
mod expressions;
use expressions::*;
mod operators;
use operators::*;
mod string;
use string::*;

use std::time::{Duration, Instant};

fn apply_all(list: Vec<i32>, cible: i32, all: bool) {
    let ops: Vec<(fn(i32, i32) -> i32, &str)> = vec![(add, "+"), (sub, "-"), (mul, "*"), (div, "/")];


    let duration: Duration;

    if all {
        let mut data = convert_epxr(list);
        let start = Instant::now();
        let res = find_operations(&mut data, cible, &ops);
        let end = Instant::now();
        duration = end.duration_since(start);

        // On affiche le résultat
        if let Some(result) = res {
            let res_final = result.iter().map(|x| expr_to_string(&x.1)).collect::<Vec<String>>();

            println!("\nRésultat trouvé :\n{:?}",res_final);
            if res_final.len() > 1 {
                println!("nombres d'expressions distinctes :{:?}", res_final.len());
            }
        }
        else {
            println!("\nAucune combinaison ne permet d'atteindre la cible.");
        }
    }
    else {
        let mut data = convert_string(list);
        let start = Instant::now();
        let res = find_operation(&mut data, cible, &ops);
        let end = Instant::now();
        duration = end.duration_since(start);

        // On affiche le résultat
        if let Some(result) = res {
            let res_final: String = result[0].1.to_string();
            println!("\nRésultat trouvé :\n{:?}",res_final);
        }
        else {
            println!("\nAucune combinaison ne permet d'atteindre la cible.");
        }
    }

    println!("Temps de la recherche : {}", duration.as_secs_f64());
}

fn main() {
    // Les parametres de l'algorithme
    let test: Vec<i32> = vec![1, 2, 3, 4];
    let cible: i32 = 1;
    apply_all(test, cible, true);
}