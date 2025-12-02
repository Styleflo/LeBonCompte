use std::collections::HashSet;
use crate::expressions::*;
use crate::operators::*;
#[allow(dead_code)]
/**
Applique l'operation passé en parametre sur les deux valeurs et ajoute le resultat au vecteur
*/
pub fn apply_operation(nums: &mut Vec<(i32, Expr)>, a: usize, b: usize, operation: (fn(i32, i32) -> i32, &str), set: &mut HashSet<String>) -> bool {

    if (operation.0 == add || operation.0 == mul) && b < a {
        return false;
    }
    if operation.0 == div && nums[b].0 == 0 {
        return false;
    }
    else if operation.0 == div && nums[a].0 % nums[b].0 != 0 {
        return false;
    }

    let res_expr = apply_operation_expression(nums[a].1.clone(), nums[b].1.clone(), operation.0);
    if nums.len() == 2 {
        let key = canonical_key(&res_expr);
        if !set.insert(key) {
            return false;
        }
    }

    let val_op = (operation.0)(nums[a].0, nums[b].0);
    if val_op < 0 {
        return false;
    }
    nums.push((val_op, res_expr));
    true
}

#[allow(dead_code)]
pub fn find_operations(nums: &mut Vec<(i32, Expr)>, target: i32, operations: &[(fn(i32, i32) -> i32, &str)]) -> Option<Vec<(i32, Expr)>> {
    fn find_operation2(nums: &mut Vec<(i32, Expr)>, target: i32, operations: &[(fn(i32, i32) -> i32, &str)], result: &mut Vec<(i32, Expr)>, set: &mut HashSet<String>) -> () {

        if nums.len() == 1 {
            if nums[0].0 == target {
                result.push(nums[0].clone());
            }
        }

        for i in 0..nums.len() {
            for j in 0..nums.len() {
                if i == j { continue; }

                for &op in operations.iter() {

                    let mut copy = nums.clone();

                    let a = apply_operation(&mut copy, i, j, op, set);
                    if a {
                        remove_expr(&mut copy, i, j);
                        find_operation2(&mut copy, target, operations, result, set);
                    }

                }
            }
        }
    }

    let mut set = HashSet::new();
    let mut res = Vec::new();

    find_operation2(nums, target, operations, &mut res, &mut set);

    if res.len() == 0 {
        None
    }
    else {
        Some(res)
    }
}

#[allow(dead_code)]
pub fn sum_test(val:usize) -> usize {
    if val == 1 { return 1 }
    return 4*(val*(val-1)) * sum_test(val-1)
}

#[allow(dead_code)]
fn sum(val:usize) -> usize {
    if val == 1 { return 1 }
    return val + sum(val-1)
}