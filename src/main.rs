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

use std::time::Instant;
use crate::expressions::Expr::Num;
use meval::eval_str;


fn main() {

    // Les parametres de l'algorithme
    let test: Vec<i32> = vec![1, 5, 6, 12, 12, 80];
    let ops: Vec<(fn(i32, i32) -> i32, &str)> = vec![(add, "+"), (sub, "-"), (mul, "*"), (div, "/")];
    let mut res: Vec<(i32, String)> = convert_string(test.clone());
    let mut res2: Vec<(i32, Expr)> = convert_epxr(test.clone());

    // L'appel de l'algorithme
    let start = Instant::now();
    let res = find_operations(&mut res2, 318, &ops);
    let end = Instant::now();
    let duration = end.duration_since(start);

    // On affiche le résultat
    if let Some(result) = res {
        let res_final: Vec<String> = result.iter().map(|x| expr_to_string(&x.1)).collect::<Vec<String>>();
        // let res_final: Vec<String> = result.iter().map(|x| canonical_key(&x.1)).collect::<Vec<String>>();

        println!("\nRésultat trouvé :\n{:?}",res_final);
        println!("nombres d'expressions distinctes :{:?}", res_final.len());
    } else {
        println!("\nAucune combinaison ne permet d'atteindre la cible.");
    }
    println!("Temps de la recherche : {}", duration.as_secs_f64());
}