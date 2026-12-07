use std::collections::{HashMap, HashSet};
use std::fmt::Debug;

use num::rational::Ratio;
use num::{Integer, Zero};
use thiserror::Error;

/// Errors that can occur while building a linear system.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum LinearSystemError {
    #[error("an equation must contain at least one coefficient")]
    EmptyEquation,
    #[error("cannot solve a system without variables")]
    EmptySystem,
    #[error("unknown variable `{0}`")]
    UnknownVariable(String),
}

/// Exact solution values for all variables that are uniquely determined.
///
/// The vector always has the same length as the solver's variable list.
/// `None` means that the value is free or depends on a free variable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SolutionValues<T>
where
    T: Integer + Clone + Debug,
{
    variables: Vec<String>,
    values: Vec<Option<Ratio<T>>>,
}

impl<T> SolutionValues<T>
where
    T: Integer + Clone + Debug,
{
    fn new(variables: Vec<String>, values: Vec<Option<Ratio<T>>>) -> Self {
        Self { variables, values }
    }

    /// Returns the exact value of `variable`, if it is uniquely determined.
    pub fn get(&self, variable: &str) -> Option<&Ratio<T>> {
        self.index_of(variable)
            .and_then(|index| self.values[index].as_ref())
    }

    /// Returns the exact value of `variable` as an integer.
    ///
    /// Returns `None` if the variable is unknown, not uniquely determined, or
    /// its value is not an integer.
    pub fn get_integer(&self, variable: &str) -> Option<T> {
        let value = self.get(variable)?;
        value.is_integer().then(|| value.to_integer())
    }

    /// Returns all variable names in solver order.
    pub fn variables(&self) -> &[String] {
        &self.variables
    }

    /// Returns all uniquely determined values in solver order.
    ///
    /// Use `variables()` to map the indices to names.
    pub fn values(&self) -> &[Option<Ratio<T>>] {
        &self.values
    }

    /// Iterates only over variables that have a uniquely determined value.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &Ratio<T>)> {
        self.variables
            .iter()
            .zip(self.values.iter())
            .filter_map(|(variable, value)| value.as_ref().map(|value| (variable.as_str(), value)))
    }

    fn index_of(&self, variable: &str) -> Option<usize> {
        self.variables.iter().position(|name| name == variable)
    }
}

/// The result of solving a linear system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Solution<T>
where
    T: Integer + Clone + Debug,
{
    /// Every variable has exactly one value.
    Unique(SolutionValues<T>),

    /// The system has infinitely many solutions.
    ///
    /// Some variables can still be uniquely determined. Those are available
    /// through `fixed_values`. For example, `X` may be fixed even if other
    /// variables of the same system are free.
    Underdetermined {
        free_variables: Vec<String>,
        fixed_values: SolutionValues<T>,
    },

    /// The equations contradict each other.
    NoSolution,
}

impl<T> Solution<T>
where
    T: Integer + Clone + Debug,
{
    /// Returns the exact value of `variable`, regardless of whether the whole
    /// system is unique or only partially determined.
    pub fn get(&self, variable: &str) -> Option<&Ratio<T>> {
        match self {
            Solution::Unique(values) => values.get(variable),
            Solution::Underdetermined { fixed_values, .. } => fixed_values.get(variable),
            Solution::NoSolution => None,
        }
    }

    /// Returns the value as an integer. See `SolutionValues::get_integer`.
    pub fn get_integer(&self, variable: &str) -> Option<T> {
        let value = self.get(variable)?;
        value.is_integer().then(|| value.to_integer())
    }

    pub fn is_unique(&self) -> bool {
        matches!(self, Solution::Unique(_))
    }

    pub fn is_underdetermined(&self) -> bool {
        matches!(self, Solution::Underdetermined { .. })
    }

    pub fn is_inconsistent(&self) -> bool {
        matches!(self, Solution::NoSolution)
    }

    /// Returns the free variable names, if the system is underdetermined.
    pub fn free_variables(&self) -> Option<&[String]> {
        match self {
            Solution::Underdetermined { free_variables, .. } => Some(free_variables),
            _ => None,
        }
    }
}

/// A builder for one equation.
///
/// The variables are automatically registered in the system when the equation
/// is added.
pub struct EquationBuilder<'a, T>
where
    T: Integer + Clone + Debug,
{
    system: &'a mut LinearSystem<T>,
    coefficients: Vec<(String, T)>,
}

impl<'a, T> EquationBuilder<'a, T>
where
    T: Integer + Clone + Debug,
{
    /// Adds one coefficient to the left-hand side.
    ///
    /// Calling this twice with the same variable adds the coefficients
    /// together.
    pub fn with(mut self, variable: impl Into<String>, coefficient: T) -> Self {
        self.coefficients.push((variable.into(), coefficient));
        self
    }

    /// Finishes the equation with its right-hand side.
    pub fn equals(self, right_hand_side: T) -> Result<(), LinearSystemError> {
        self.system.add_equation(self.coefficients, right_hand_side)
    }
}

/// An integer linear system with exact rational solutions.
///
/// The input coefficients and right-hand sides are integers, but intermediate
/// results are stored as exact fractions. This means that no floating-point
/// rounding occurs.
#[derive(Debug, Clone)]
pub struct LinearSystem<T>
where
    T: Integer + Clone + Debug,
{
    variables: Vec<String>,
    variable_indices: HashMap<String, usize>,
    coefficients: Vec<Vec<T>>,
    right_hand_sides: Vec<T>,
}

impl<T> Default for LinearSystem<T>
where
    T: Integer + Clone + Debug,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<T> LinearSystem<T>
where
    T: Integer + Clone + Debug,
{
    pub fn new() -> Self {
        Self {
            variables: Vec::new(),
            variable_indices: HashMap::new(),
            coefficients: Vec::new(),
            right_hand_sides: Vec::new(),
        }
    }

    /// Registers a variable and returns its index.
    ///
    /// Registering the same name twice is allowed and returns the existing
    /// index.
    pub fn add_variable(&mut self, variable: impl Into<String>) -> usize {
        let variable = variable.into();
        if let Some(index) = self.variable_indices.get(&variable) {
            return *index;
        }

        let index = self.variables.len();
        self.variables.push(variable.clone());
        self.variable_indices.insert(variable, index);

        for row in &mut self.coefficients {
            row.push(T::zero());
        }

        index
    }

    /// Adds one equation to the system.
    ///
    /// Unknown variables are registered automatically. Repeated variables in
    /// the same equation are summed.
    pub fn add_equation<S, I>(
        &mut self,
        coefficients: I,
        right_hand_side: T,
    ) -> Result<(), LinearSystemError>
    where
        S: Into<String>,
        I: IntoIterator<Item = (S, T)>,
    {
        let terms: Vec<(String, T)> = coefficients
            .into_iter()
            .map(|(variable, coefficient)| (variable.into(), coefficient))
            .collect();

        if terms.is_empty() {
            return Err(LinearSystemError::EmptyEquation);
        }

        for (variable, _) in &terms {
            self.add_variable(variable.clone());
        }

        let mut row = vec![T::zero(); self.variables.len()];
        for (variable, coefficient) in terms {
            let index = self.variable_indices[&variable];
            row[index] = row[index].clone() + coefficient;
        }

        self.coefficients.push(row);
        self.right_hand_sides.push(right_hand_side);
        Ok(())
    }

    /// Starts building an equation.
    ///
    /// # Example
    ///
    /// ```
    /// # use advent_of_code::utils::linear_system::LinearSystem;
    /// let mut system = LinearSystem::<i128>::new();
    /// system.equation()
    ///     .with("x", 2)
    ///     .with("y", 1)
    ///     .equals(5)?;
    /// # Ok::<(), advent_of_code::utils::linear_system::LinearSystemError>(())
    /// ```
    pub fn equation(&mut self) -> EquationBuilder<'_, T> {
        EquationBuilder {
            system: self,
            coefficients: Vec::new(),
        }
    }

    pub fn variables(&self) -> &[String] {
        &self.variables
    }

    pub fn equation_count(&self) -> usize {
        self.coefficients.len()
    }

    pub fn variable_count(&self) -> usize {
        self.variables.len()
    }

    /// Solves only the connected component containing `variable`.
    ///
    /// This is useful when the complete input contains unrelated equations
    /// and only one variable is of interest. The returned solution contains
    /// only the variables of that component.
    pub fn solve_for(&self, variable: &str) -> Result<Solution<T>, LinearSystemError> {
        let target = *self
            .variable_indices
            .get(variable)
            .ok_or_else(|| LinearSystemError::UnknownVariable(variable.to_string()))?;

        // A contradictory equation without variables belongs to no component,
        // but still makes the complete system unsolvable.
        if self
            .coefficients
            .iter()
            .zip(self.right_hand_sides.iter())
            .any(|(row, right_hand_side)| {
                row.iter().all(Zero::is_zero) && !right_hand_side.is_zero()
            })
        {
            return Ok(Solution::NoSolution);
        }

        let mut adjacency = vec![Vec::new(); self.variables.len()];
        for row in &self.coefficients {
            let variables: Vec<usize> = row
                .iter()
                .enumerate()
                .filter_map(|(index, coefficient)| (!coefficient.is_zero()).then_some(index))
                .collect();

            for i in 0..variables.len() {
                for j in i + 1..variables.len() {
                    let first = variables[i];
                    let second = variables[j];
                    adjacency[first].push(second);
                    adjacency[second].push(first);
                }
            }
        }

        let mut component = HashSet::new();
        let mut stack = vec![target];
        while let Some(identifier) = stack.pop() {
            if component.insert(identifier) {
                stack.extend(adjacency[identifier].iter().copied());
            }
        }

        let mut component_variables: Vec<usize> = component.into_iter().collect();
        component_variables.sort_unstable();

        let mut local_index = vec![None; self.variables.len()];
        let mut subsystem = LinearSystem::new();
        for (local, global) in component_variables.iter().copied().enumerate() {
            local_index[global] = Some(local);
            subsystem.add_variable(self.variables[global].clone());
        }

        for (row, right_hand_side) in self.coefficients.iter().zip(self.right_hand_sides.iter()) {
            let terms: Vec<(String, T)> = row
                .iter()
                .enumerate()
                .filter(|(_, coefficient)| !coefficient.is_zero())
                .filter_map(|(global, coefficient)| {
                    local_index[global]
                        .map(|local| (subsystem.variables[local].clone(), coefficient.clone()))
                })
                .collect();

            if !terms.is_empty() {
                subsystem.add_equation(terms, right_hand_side.clone())?;
            }
        }

        subsystem.solve()
    }

    /// Solves the system using Gauss-Jordan elimination.
    pub fn solve(&self) -> Result<Solution<T>, LinearSystemError> {
        if self.variables.is_empty() {
            return Err(LinearSystemError::EmptySystem);
        }

        let mut matrix = RationalMatrix::from_system(self);
        let columns = matrix.columns();

        let mut pivot_columns = Vec::new();
        let mut pivot_row = 0;

        for column in 0..columns {
            if pivot_row == matrix.row_count() {
                break;
            }

            let Some(selected_row) = matrix.find_row_with_nonzero_in(column, pivot_row) else {
                continue;
            };

            matrix.swap_rows(pivot_row, selected_row);
            matrix.normalize_pivot_row(pivot_row, column);
            matrix.eliminate_column(column, pivot_row);

            pivot_columns.push(column);
            pivot_row += 1;
        }

        if matrix.is_inconsistent(pivot_columns.len()) {
            return Ok(Solution::NoSolution);
        }

        let free_columns: Vec<usize> = (0..columns)
            .filter(|column| !pivot_columns.contains(column))
            .collect();

        // A pivot variable is fixed if its row does not depend on any free
        // variable. This is important for systems like part 2, where the
        // whole system is underdetermined but X itself is still unique.
        let mut values: Vec<Option<Ratio<T>>> = vec![None; columns];
        for (row, column) in pivot_columns.iter().copied().enumerate() {
            let depends_on_free_variable = free_columns
                .iter()
                .any(|free_column| !matrix[row][*free_column].is_zero());

            if !depends_on_free_variable {
                values[column] = Some(matrix[row][columns].clone());
            }
        }

        let solution_values = SolutionValues::new(self.variables.clone(), values);

        if free_columns.is_empty() {
            Ok(Solution::Unique(solution_values))
        } else {
            let free_variables = free_columns
                .into_iter()
                .map(|column| self.variables[column].clone())
                .collect();

            Ok(Solution::Underdetermined {
                free_variables,
                fixed_values: solution_values,
            })
        }
    }
}

/// Internal matrix representation. The last column is the right-hand side.
struct RationalMatrix<T>
where
    T: Integer + Clone + Debug,
{
    columns: usize,
    rows: Vec<Vec<Ratio<T>>>,
}

impl<T> RationalMatrix<T>
where
    T: Integer + Clone + Debug,
{
    fn from_system(system: &LinearSystem<T>) -> Self {
        let rows = system
            .coefficients
            .iter()
            .zip(system.right_hand_sides.iter())
            .map(|(coefficients, right_hand_side)| {
                let mut row: Vec<Ratio<T>> = coefficients
                    .iter()
                    .cloned()
                    .map(Ratio::from_integer)
                    .collect();
                row.push(Ratio::from_integer(right_hand_side.clone()));
                row
            })
            .collect();

        Self {
            columns: system.variables.len(),
            rows,
        }
    }

    fn columns(&self) -> usize {
        self.columns
    }

    fn row_count(&self) -> usize {
        self.rows.len()
    }

    fn find_row_with_nonzero_in(&self, column: usize, start_row: usize) -> Option<usize> {
        (start_row..self.row_count()).find(|row| !self[*row][column].is_zero())
    }

    fn swap_rows(&mut self, first: usize, second: usize) {
        self.rows.swap(first, second);
    }

    fn multiply_row(&mut self, row: usize, factor: &Ratio<T>) {
        for value in &mut self.rows[row] {
            *value = value.clone() * factor.clone();
        }
    }

    fn normalize_pivot_row(&mut self, row: usize, column: usize) {
        let pivot = self[row][column].clone();
        self.multiply_row(row, &pivot.recip());
    }

    /// Subtracts `factor * source_row` from `target_row`.
    fn add_scaled_row(&mut self, target_row: usize, source_row: usize, factor: &Ratio<T>) {
        let source = self.rows[source_row].clone();

        for (target, source) in self.rows[target_row].iter_mut().zip(source.iter()) {
            *target = target.clone() - factor.clone() * source.clone();
        }
    }

    fn eliminate_column(&mut self, column: usize, pivot_row: usize) {
        for row in 0..self.row_count() {
            if row == pivot_row {
                continue;
            }

            let factor = self[row][column].clone();
            if factor.is_zero() {
                continue;
            }

            self.add_scaled_row(row, pivot_row, &factor);
        }
    }

    fn is_inconsistent(&self, first_non_pivot_row: usize) -> bool {
        (first_non_pivot_row..self.row_count()).any(|row| {
            self.rows[row][..self.columns].iter().all(Zero::is_zero)
                && !self.rows[row][self.columns].is_zero()
        })
    }
}

impl<T> std::ops::Index<usize> for RationalMatrix<T>
where
    T: Integer + Clone + Debug,
{
    type Output = Vec<Ratio<T>>;

    fn index(&self, index: usize) -> &Self::Output {
        &self.rows[index]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestSystem = LinearSystem<i128>;

    #[test]
    fn solves_unique_system() -> Result<(), LinearSystemError> {
        let mut system = TestSystem::new();

        system.equation().with("x", 2).with("y", 1).equals(5)?;
        system.equation().with("x", 1).with("y", -1).equals(1)?;

        let solution = system.solve()?;

        assert!(solution.is_unique());
        assert_eq!(solution.get_integer("x"), Some(2));
        assert_eq!(solution.get_integer("y"), Some(1));
        Ok(())
    }

    #[test]
    fn solves_part_2_style_system_with_fixed_x() -> Result<(), LinearSystemError> {
        // C = 20, E = 10
        // B is between A and C
        // A is between X and B
        // E is between X and B
        //
        // X is not directly assigned, but is uniquely determined as 5.
        let mut system = TestSystem::new();

        system.equation().with("C", 1).equals(20)?;
        system.equation().with("E", 1).equals(10)?;
        system
            .equation()
            .with("B", 2)
            .with("A", -1)
            .with("C", -1)
            .equals(0)?;
        system
            .equation()
            .with("A", 2)
            .with("X", -1)
            .with("B", -1)
            .equals(0)?;
        system
            .equation()
            .with("E", 2)
            .with("X", -1)
            .with("B", -1)
            .equals(0)?;

        let solution = system.solve()?;

        assert!(solution.is_unique());
        assert_eq!(solution.get_integer("X"), Some(5));
        assert_eq!(solution.get_integer("A"), Some(10));
        assert_eq!(solution.get_integer("B"), Some(15));
        assert_eq!(solution.get_integer("C"), Some(20));
        assert_eq!(solution.get_integer("E"), Some(10));
        Ok(())
    }

    #[test]
    fn reports_underdetermined_system_but_keeps_fixed_values() -> Result<(), LinearSystemError> {
        let mut system = TestSystem::new();

        system.equation().with("X", 1).equals(5)?;
        system
            .equation()
            .with("A", 2)
            .with("X", -1)
            .with("B", -1)
            .equals(0)?;

        let solution = system.solve()?;

        assert!(solution.is_underdetermined());
        assert_eq!(solution.get_integer("X"), Some(5));
        assert_eq!(solution.get("A"), None);
        assert_eq!(solution.free_variables(), Some(&["B".to_string()][..]));
        Ok(())
    }

    #[test]
    fn solve_for_ignores_unrelated_components() -> Result<(), LinearSystemError> {
        let mut system = TestSystem::new();

        system.equation().with("x", 1).equals(5)?;
        system.equation().with("unrelated_a", 1).equals(1)?;
        system
            .equation()
            .with("unrelated_b", 2)
            .with("unrelated_a", -1)
            .equals(0)?;

        let solution = system.solve_for("x")?;

        assert!(solution.is_unique());
        assert_eq!(solution.get_integer("x"), Some(5));
        assert_eq!(solution.get("unrelated_a"), None);
        Ok(())
    }

    #[test]
    fn solve_for_keeps_fixed_x_in_underdetermined_component() -> Result<(), LinearSystemError> {
        let mut system = TestSystem::new();

        system.equation().with("X", 1).equals(5)?;
        system
            .equation()
            .with("A", 2)
            .with("X", -1)
            .with("B", -1)
            .equals(0)?;

        let solution = system.solve_for("X")?;

        assert!(solution.is_underdetermined());
        assert_eq!(solution.get_integer("X"), Some(5));
        Ok(())
    }

    #[test]
    fn reports_unknown_variable() {
        let system = TestSystem::new();

        assert_eq!(
            system.solve_for("missing"),
            Err(LinearSystemError::UnknownVariable("missing".to_string()))
        );
    }

    #[test]
    fn reports_inconsistent_system() -> Result<(), LinearSystemError> {
        let mut system = TestSystem::new();

        system.equation().with("x", 1).equals(1)?;
        system.equation().with("x", 1).equals(2)?;

        assert!(system.solve()?.is_inconsistent());
        Ok(())
    }

    #[test]
    fn solves_fractional_solution_exactly() -> Result<(), LinearSystemError> {
        let mut system = TestSystem::new();

        system.equation().with("x", 2).equals(1)?;

        let solution = system.solve()?;

        assert!(solution.is_unique());
        assert_eq!(solution.get("x"), Some(&Ratio::new(1, 2)));
        assert_eq!(solution.get_integer("x"), None);
        Ok(())
    }

    #[test]
    fn sums_repeated_coefficients() -> Result<(), LinearSystemError> {
        let mut system = TestSystem::new();

        system.equation().with("x", 1).with("x", 1).equals(4)?;

        let solution = system.solve()?;

        assert_eq!(solution.get_integer("x"), Some(2));
        Ok(())
    }

    #[test]
    fn rejects_empty_equation() {
        let mut system = TestSystem::new();

        let result = system.equation().equals(1);

        assert_eq!(result, Err(LinearSystemError::EmptyEquation));
    }

    #[test]
    fn registers_variables_automatically() -> Result<(), LinearSystemError> {
        let mut system = TestSystem::new();

        system.equation().with("b", 1).equals(2)?;
        system.equation().with("a", 1).with("b", -1).equals(0)?;

        assert_eq!(system.variables(), &["b".to_string(), "a".to_string()]);
        assert_eq!(system.variable_count(), 2);
        assert_eq!(system.equation_count(), 2);
        assert_eq!(system.solve()?.get_integer("a"), Some(2));
        Ok(())
    }
}
