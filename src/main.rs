use rand::seq::SliceRandom;
use rand::Rng;

/// Represents a city with 2D coordinates.
#[derive(Debug, Clone, Copy)]
struct City {
    x: f64,
    y: f64,
}

impl City {
    /// Calculates the Euclidean distance to another city.
    fn distance_to(&self, other: &City) -> f64 {
        ((self.x - other.x).powi(2) + (self.y - other.y).powi(2)).sqrt()
    }
}

/// Represents a tour, which is an ordered list of city indices.
struct Tour<'a> {
    cities: &'a [City],
    order: Vec<usize>,
    distance: f64,
}

impl<'a> Tour<'a> {
    /// Creates a new tour from a given order of city indices.
    fn new(cities: &'a [City], order: Vec<usize>) -> Self {
        let mut tour = Tour { cities, order, distance: 0.0 };
        tour.recalculate_distance();
        tour
    }

    /// Creates a random initial tour.
    fn new_random(cities: &'a [City]) -> Self {
        let mut order: Vec<usize> = (0..cities.len()).collect();
        order.shuffle(&mut rand::rng());
        Self::new(cities, order)
    }

    /// Recalculates the total distance of the tour.
    fn recalculate_distance(&mut self) {
        let mut total_distance = 0.0;
        for i in 0..self.order.len() {
            let current_city_idx = self.order[i];
            // Connect to the next city, or wrap around to the start from the last city.
            let next_city_idx = self.order[(i + 1) % self.order.len()];
            
            let current_city = &self.cities[current_city_idx];
            let next_city = &self.cities[next_city_idx];
            
            total_distance += current_city.distance_to(next_city);
        }
        self.distance = total_distance;
    }

    /// Creates a new neighboring tour by swapping two cities (2-opt swap).
    fn create_neighbor(&self) -> Self {
        let mut new_order = self.order.clone();
        let mut rng = rand::rng();
        
        // Get two distinct random indices.
        let i = rng.random_range(0..new_order.len());
        let mut j = rng.random_range(0..new_order.len());
        while i == j {
            j = rng.random_range(0..new_order.len());
        }

        // The sub-section between the two indices is reversed.
        let (start, end) = if i < j { (i, j) } else { (j, i) };
        new_order[start..=end].reverse();
        
        Self::new(self.cities, new_order)
    }
}

/// The core simulated annealing algorithm.
fn simulated_annealing(cities: &'_ [City]) -> Tour<'_> {
    // --- Algorithm Parameters ---
    // Initial temperature: high value allows the algorithm to explore more of the solution space.
    let mut temperature = 10000.0;
    // Cooling rate: determines how quickly the temperature decreases.
    let cooling_rate = 0.9995;
    // Absolute minimum temperature to stop the algorithm.
    let min_temperature = 1.0;

    // 1. Initialise with a random solution
    let mut current_solution = Tour::new_random(cities);
    let mut best_solution = Tour::new(cities, current_solution.order.clone());

    println!(
        "Initial random tour distance: {:.2}",
        current_solution.distance
    );

    // 2. Loop until the system has cooled down
    while temperature > min_temperature {
        // 3. Generate a neighboring solution
        let new_solution = current_solution.create_neighbor();

        // 4. Calculate the energy difference (cost difference)
        let current_energy = current_solution.distance;
        let new_energy = new_solution.distance;
        let energy_delta = new_energy - current_energy;

        // 5. Decide whether to accept the new solution
        // Always accept if it's better.
        // If it's worse, accept it with a certain probability based on the temperature.
        if energy_delta < 0.0 || acceptance_probability(energy_delta, temperature) > rand::rng().random::<f64>() {
            current_solution = new_solution;
        }

        // 6. Update the best solution found so far
        if current_solution.distance < best_solution.distance {
            best_solution = Tour::new(cities, current_solution.order.clone());
        }

        // 7. Cool the temperature
        temperature *= cooling_rate;
    }

    best_solution
}

/// Calculates the probability of accepting a worse solution.
/// The probability decreases as the temperature drops.
fn acceptance_probability(energy_delta: f64, temperature: f64) -> f64 {
    // This is the core of the Metropolis-Hastings criterion used in simulated annealing.
    (-energy_delta / temperature).exp()
}

fn main() {
    // --- Problem Setup ---
    // Create a list of cities. You can add more or change their coordinates.
    let cities = vec![
        City { x: 60.0, y: 200.0 }, City { x: 180.0, y: 200.0 },
        City { x: 80.0, y: 180.0 },  City { x: 140.0, y: 180.0 },
        City { x: 20.0, y: 160.0 },  City { x: 100.0, y: 160.0 },
        City { x: 200.0, y: 160.0 }, City { x: 140.0, y: 140.0 },
        City { x: 40.0, y: 120.0 },  City { x: 100.0, y: 120.0 },
        City { x: 180.0, y: 100.0 }, City { x: 60.0, y: 80.0 },
        City { x: 120.0, y: 80.0 },  City { x: 180.0, y: 60.0 },
        City { x: 20.0, y: 40.0 },   City { x: 100.0, y: 40.0 },
        City { x: 200.0, y: 40.0 },  City { x: 20.0, y: 20.0 },
        City { x: 60.0, y: 20.0 },   City { x: 160.0, y: 20.0 },
    ];

    println!("Starting combinatorial optimisation for TSP...");
    println!("Number of cities: {}", cities.len());

    // Run the algorithm
    let final_solution = simulated_annealing(&cities);

    println!("-------------------------------------------------");
    println!("Optimisation finished.");
    println!("Final optimised tour distance: {:.2}", final_solution.distance);
    println!("Final tour order (by city index): {:?}", final_solution.order);
}
