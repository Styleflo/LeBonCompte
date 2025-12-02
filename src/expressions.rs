use crate::expressions::Expr::{Add, Div, Mul, Sub};
use crate::operators::{mul, sub, add};

#[derive(Clone, Eq, PartialEq, Hash, Debug)]
#[allow(dead_code)]
pub enum Expr {
    Num(i32),
    Add(Vec<Expr>),
    Mul(Vec<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
}

#[allow(dead_code)]
pub fn canonical_key(expr: &Expr) -> String {
    match expr {
        Expr::Num(n) => format!("{}", n),

        Expr::Add(list) => {
            let mut flat: Vec<Expr> = Vec::new();
            for e in list {
                match e {
                    Expr::Add(sub) => flat.extend(sub.clone()), // fusion des Adds imbriqués
                    _ => flat.push(e.clone()),
                }
            }
            let mut keys: Vec<String> = flat.iter().map(canonical_key).collect();
            keys.sort();
            format!("+({})", keys.join(","))
        }

        Expr::Mul(list) => {
            let mut flat: Vec<Expr> = Vec::new();
            for e in list {
                match e {
                    Expr::Mul(sub) => flat.extend(sub.clone()),
                    _ => flat.push(e.clone()),
                }
            }
            let mut keys: Vec<String> = flat.iter().map(canonical_key).collect();
            keys.sort();
            format!("*({})", keys.join(","))
        }

        Expr::Sub(a, b) => format!("-({},{})", canonical_key(a), canonical_key(b)),
        Expr::Div(a, b) => format!("/({},{})", canonical_key(a), canonical_key(b)),
    }
}


#[allow(dead_code)]
pub fn apply_operation_expression(expr1: Expr, expr2: Expr, operation: fn(i32, i32) -> i32) -> Expr {
    if operation == add {
        Add(vec![expr1, expr2])
    }
    else if operation == mul {
        Mul(vec![expr1, expr2])
    }
    else if operation == sub {
        Sub(Box::new(expr1), Box::new(expr2))
    }
    else {
        Div(Box::new(expr1), Box::new(expr2))
    }
}

#[allow(dead_code)]
/**
Permet de retirer d'un vecteur les deux valeurs des indices passés en paramêtres
*/
pub fn remove_expr(nums: &mut Vec<(i32, Expr)>, a: usize, b: usize) {
    if a == b {
        nums.remove(a);
    } else if a > b {
        nums.remove(a);
        nums.remove(b);
    } else {
        nums.remove(b);
        nums.remove(a);
    }
}

#[allow(dead_code)]
pub fn convert_epxr(nums: Vec<i32>) -> Vec<(i32, Expr)> {
    nums.into_iter().map(|x| (x, Expr::Num(x))).collect()
}

#[allow(dead_code)]
pub fn expr_to_string(expr: &Expr) -> String {
    fn helper(expr: &Expr, parent_prec: i32) -> String {
        match expr {
            Expr::Num(n) => n.to_string(),

            Expr::Add(list) => {
                let s: Vec<String> = list.iter().map(|e| helper(e, 1)).collect();
                let res = s.join("+");
                if parent_prec > 1 { format!("({})", res) } else { res }
            }

            Expr::Mul(list) => {
                let s: Vec<String> = list.iter().map(|e| helper(e, 2)).collect();
                let res = s.join("*");
                if parent_prec > 2 { format!("({})", res) } else { res }
            }

            Expr::Sub(a, b) => {
                let left = helper(a, 1);
                let right = helper(b, 2); // droit doit être évalué avant
                let res = format!("{}-{}", left, right);
                if parent_prec > 1 { format!("({})", res) } else { res }
            }

            Expr::Div(a, b) => {
                let left = helper(a, 2);
                let right = helper(b, 3); // droit doit être évalué avant
                let res = format!("{}/{}", left, right);
                if parent_prec > 2 { format!("({})", res) } else { res }
            }
        }
    }

    helper(expr, 0)
}
