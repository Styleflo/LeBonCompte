
#[allow(dead_code)]
/**
Permet de retirer d'un vecteur les deux valeurs des indices passés en paramêtres
*/
pub fn remove_string(nums: &mut Vec<(i32, String)>, a: usize, b: usize) {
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
/**
Permet de convertir un vecteur d'entier (positif et négatif) en
un vecteur de tuples d'entier et de sa string associée.
*/
pub fn convert_string(nums: Vec<i32>) -> Vec<(i32, String)> {
    nums.into_iter().map(|x| (x, x.to_string())).collect()
}