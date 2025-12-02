use crate::operators::*;
use crate::string::*;

#[allow(dead_code)]
/**
Applique l'operation passé en parametre sur les deux valeurs et ajoute le resultat au vecteur
*/
pub fn apply_operation(nums: &mut Vec<(i32, String)>, a: usize, b: usize, operation: (fn(i32, i32) -> i32, &str)) -> bool {

    if (operation.0 == add || operation.0 == mul) && b < a {
        return false;
    }
    else if operation.0 == div && nums[b].0 == 0 {
        return false;
    }
    else if operation.0 == div && nums[a].0 % nums[b].0 != 0 {
        return false;
    }
    let val_op = (operation.0)(nums[a].0, nums[b].0);

    if val_op < 0 {
        return false;
    }
    let result = format!("({}{}{})", nums[a].1, operation.1, nums[b].1);
    nums.push((val_op, result));
    true
}

#[allow(dead_code)]
/**
Applique l'operation passé en parametre sur les deux valeurs et ajoute le resultat au vecteur
*/
pub fn find_operation(nums: &mut Vec<(i32, String)>, target: i32, operations: &[(fn(i32, i32) -> i32, &str)]) -> Option<Vec<(i32, String)>> {

    if nums.len() == 1 {
        if nums[0].0 == target {
            return Some(nums.clone());
        }
        else {
            return None;
        }
    }

    for i in 0..nums.len() {
        for j in 0..nums.len() {

            if i == j {
                continue;
            }

            for &op in operations.iter() {

                let mut copy = nums.clone();
                let apply_true = apply_operation(&mut copy, i, j, op);

                if apply_true {
                    remove_string(&mut copy, i, j);
                    if let Some(res) = find_operation(&mut copy, target, operations) {
                        return Some(res);
                    }
                }
            }
        }
    }
    None
}