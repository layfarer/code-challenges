use std::collections::{HashMap, VecDeque};

impl Solution {
    pub fn find_all_recipes(
        recipes: Vec<String>,
        ingredients: Vec<Vec<String>>,
        supplies: Vec<String>,
    ) -> Vec<String> {
        let mut adj: HashMap<&str, Vec<&str>> = HashMap::new();
        let mut indeg: HashMap<&str, usize> = HashMap::new();

        for (recipe, ings) in recipes.iter().zip(&ingredients) {
            indeg.insert(recipe, ings.len());
            for ing in ings {
                adj.entry(ing).or_default().push(recipe);
            }
        }

        let mut can_make = Vec::new();
        let mut q: VecDeque<&str> = supplies.iter().map(String::as_str).collect();

        while let Some(item) = q.pop_front() {
            for &recipe in adj.get(item).into_iter().flatten() {
                let deg = indeg.get_mut(recipe).unwrap();
                *deg -= 1;
                if *deg == 0 {
                    q.push_back(recipe);
                    can_make.push(recipe.to_owned());
                }
            }
        }

        can_make
    }
}
