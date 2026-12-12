use std::fmt;

// ---------- 1. BASICS ----------

pub fn greet(name: &str) -> String {
    // TODO: return "Hello, <name>!"
    format!("Hello, {}!", name)

    // letzte Zeile ohne Semikolon automatisch der Rückgabewert
    // format erstellt formatierten String
    // {} -> zum einsetzen der name Variable
    // fn steht für methode
    // &str = nur lesen nicht verändern
}

pub fn sum(nums: &[i32]) -> i32 {
    // TODO: sum all elements using an iterator
    nums.iter().sum()

    // .iter() geht alle Elemente durch
    // -> i32 bedeutet Ganzzahl (32-Bit)
}

pub fn flip(b: bool) -> bool {
    // TODO: return the opposite boolean
    !b
}

// ---------- 2. OWNERSHIP & BORROWING ----------

pub fn take_ownership(s: String) -> usize {
    // TODO: return the length of s (taking ownership)
    // hint: no borrowing here; s moves in
    s.len()

    // usize = vorzeichenlose Ganzzahl (positiv)
}

pub fn borrow_first_char(s: &str) -> Option<char> {
    // TODO: return the first char without taking ownership
    s.chars().next()

    // chars() macht iterator über String
    // next() nimmt den ersten char
    // Option returned entweder Some oder None, Some heisst ein Wert is vorhanden
}

pub fn push_exclamation(s: &mut String) {
    // TODO: mutate s by appending a single '!' character
    s.push('!');

    // push ist wie append
    // &mut ist ausgeborgt aber erlaubt zu verändern
}

// ---------- 3. STRUCTS, ENUMS, METHODS ----------

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

// derive sagt für Point zu Rust, dass es bestimmte Funktionen automatisch für Struktur erzeugen soll
// debug zur fehlersuche
// partialEq erlaubt vergleiche

// struct erstellt Datentyp Point, wie Bauplan für Objekte (Klasse mit Attributen)
// f64 -> mit nachkommastellen (wie double, 64-Bit)

impl Point {
    pub fn distance_to(&self, other: &Point) -> f64 {
        // TODO: Euclidean distance
        let dx = self.x - other.x;
        let dy = self.y - other.y;

        (dx * dx + dy * dy).sqrt()
        // Satz des Pythagoras
    }

    pub fn origin() -> Self {
        Self { x: 0.0, y: 0.0 }
    }

    // origin erstellt den Ursprung 0,0 und gibt ihn zurück
}

// impl sind die Methoden zur Klasse Point
// &self weil bei distance_to braucht man das eigene + andere Objekt

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    Circle { center: Point, radius: f64 },
    Rect { top_left: Point, w: f64, h: f64 },
    Triangle { a: Point, b: Point, c: Point },
}

impl Shape {
    pub fn area(&self) -> f64 {
        // TODO: match on self, compute area
        match self {
            Shape::Circle { radius, .. } => std::f64::consts::PI * radius * radius,
            Shape::Rect { w, h, .. } => w * h,
            Shape::Triangle { a, b, c } => {
                ((a.x * (b.y - c.y) + b.x * (c.y - a.y) + c.x * (a.y - b.y)).abs()) / 2.0
            }
        }

        // match self => schaut welche Form in self gespeichert wird
        // Wenn shape ist Circle, hole radius, berechne Fläche
        // Wenn shape ist Rect, hole w und h, berechne Fläche
        // std::f64::consts::PI ist Pi
    }
}

// additional
impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

// struct = Ein Typ mit festen Feldern.
// enum = Ein Typ mit mehreren möglichen Varianten (Circle, Rect)

// ---------- 4. TRAITS & GENERICS ----------

pub trait Plottable {
    fn x(&self) -> f64;
    fn y(&self) -> f64;
}

// trait wie Interface -> jeder Typ, der Plottable implementiert, muss die zwei Methoden haben

impl Plottable for Point {
    fn x(&self) -> f64 {
        self.x
    }
    fn y(&self) -> f64 {
        self.y
    }
}

impl Plottable for (f64, f64) {
    fn x(&self) -> f64 {
        self.0
    }
    fn y(&self) -> f64 {
        self.1
    }
}

// Tupel = sammlung von mehreren werten die in einer Variable gespeichert werden (bsp: let person = ("Julia", 18, 1.70);)

// Return a reference to the item farthest from the origin.
// Note the explicit lifetime tying the returned reference to the input slice.

pub fn furthest_from_origin<T: Plottable>(items: &[T]) -> Option<&T> {
    // TODO: iterate, compute squared distance, track max, return reference
    items.iter().max_by(|a, b| {
        let dist_a = a.x() * a.x() + a.y() * a.y();
        let dist_b = b.x() * b.x() + b.y() * b.y();

        dist_a.total_cmp(&dist_b)
    })
}

// funktion akzeptiert jeden Datentyp der das interface Plottable implementiert
// max_by = Sucht das Element mit dem größten Vergleichswert
// dist_a.total_cmp(&dist_b) = vergleicht und entscheider welcher weiter entfernt ist

// ---------- 5. ERRORS & OPTION/RESULT ----------

pub fn parse_port(s: &str) -> Result<u16, String> {
    // TODO: parse string into u16; map errors into a friendly String
    // hint: use s.parse::<u16>()
    s.parse::<u16>().map_err(|_| "Ungültiger Port".to_string())
}

// u16 = vorzeichenlose Ganzzahl zwischen 0-65.535
// Result<u16, String> => entweder Zahl (passt) oder Fehlermeldung
// |_| => Fehlermeldung wird ignoriert

// ---------- 6. ITERATORS & CLOSURES ----------

pub fn even_squares(n: u32) -> Vec<u32> {
    // TODO: all even numbers from 0..=n, squared, collected to Vec
    // hint: (0..=n).filter(...).map(...).collect()
    (0..=n).filter(|x| x % 2 == 0).map(|x| x * x).collect()
}

// .filter(|x| x % 2 == 0): Behält nur gerade Zahlen
// .map(|x| x * x): Quadriert jede Zahl
// .collect(): Sammelt alle Ergebnisse in einem Vec<u32>
// Vec<u32> => Vec steht für Liste, Liste an Zahlen


// additional
pub fn min_by_key<T, K: Ord>(items: &[T], key: impl Fn(&T) -> K) -> Option<&T> {
    items.iter().min_by_key(|item| key(item))
}
// ---------- 7. USING A CRATE (rand) ----------

pub fn roll_dice(sides: u8) -> u8 {
    // TODO: return a value in 1..=sides using rand::Rng
    // note: assume sides >= 1
    use rand::Rng;

    let mut rng = rand::thread_rng();
    rng.gen_range(1..=sides)
}

// use rand::Rng; importiert die random funkionen
// thread_rng() erstellt zufallsgenerator
// gen_range(1..=sides) erstellt zufällige zahl zwischen 1 und sides (inkl)
// .. und ..= stehen für bereiche, mit = ist letzte Zahl inkludiert
