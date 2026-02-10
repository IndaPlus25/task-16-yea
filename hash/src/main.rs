use std::{fs, io::{Write, stdin}};

// The hash database with all of the functions, contains a list of vectors with tuples of two generic datatypes
struct Hash<T, W> {
    cells: Vec<Cell<T,W>>,
    size: usize,
}

// a struct to hold two generic datatypes in a tuple
struct Cell<T,W> {
    cell: Vec<(T,W)>,
}

// trait for to implement for any datatype you want to use the Hash structure with
trait Hashable {
    fn hash(&self) -> usize;
}

// function to turn a string into a hash id for the Hash data structure
impl Hashable for String {
    fn hash(&self) -> usize {
        let mut value: usize = 0;

        // loops for each character in the key entry and changes the base value by multiplying with a prime number and adding the characters value + another prime number
        for c in self.chars() {
            let v = match c {
                'a'..='z' => (c as u8 - b'a' + 17) as usize,
                'A'..='Z' => (c as u8 - b'A' + 31) as usize,
                '0'..='9' => (c as u8 - b'0' + 59) as usize,
                _ => (c as u8 + 67) as usize
            };

            // Wrapping so it doesn't overflow and other shenanigans
            value = value.wrapping_mul(31).wrapping_add(v);
        }
        value
    }
}

// Functions for the Hash data structure, the generic type for the key needs to be comparable and use display and the generic type for the value needs display
impl<T: Hashable + Eq + std::fmt::Display, W: std::fmt::Display> Hash<T,W> {
    // constructor, make it with the initial maximum size of 10 cells/entries
    fn new() -> Self {
        let mut cells: Vec<Cell<T,W>> = Vec::new();
        for _i in 0..10 {
            cells.push(Cell {cell: Vec::new()});
        }

        Hash {cells, size: 0}
    }

    // Read from an inputted file to the Hash structure, each line gets read and inserted into a newly created instance of Hash and returns it
    fn load(file_path: &str) -> Hash<String, String>{
        let mut map: Hash<String, String> = Hash::new();
        let file = fs::read_to_string(file_path).unwrap_or("".to_string());
        for line in file.lines() {
            let sections: Vec<&str> = line.split(',').collect();
            if sections.len() < 2 {
                continue;
            }
            let key = sections[0].to_string();
            let value = sections[1].to_string();
            map.insert(key, value);
        }

        map
    }

    // Save changes to the file by overwriting it with the newest version
    fn save(&self, file_path: &str) {
        let mut file = std::fs::File::create(file_path).expect("File couldn't be created");
        let file_data = self.select_all();
        for cell in file_data {
            writeln!(file, "{},{}", cell.0,cell.1);
        }
    }

    // Delete a cell/entry by searching it's key/index
    fn delete(&mut self, key: T) {
        let index = self.get_index(&key);
        
        // if the item with the same key/index exists, remove it and place the latest cell/entry into the empty spot to avoid fragmented data
        if let Some(item) = self.cells[index].cell.iter().position(|c|c.0 == key ) {
            self.cells[index].cell.swap_remove(item);
        }
    }

    // replace a value if a key already exists, otherwise make a new cell/entry and push it to the database
    fn insert(&mut self, key: T, value: W) {
        let index = self.get_index(&key);
        for (t,w) in self.cells[index].cell.iter_mut() {
            if *t == key {
                *w = value;
                return;
            }
        }

        self.cells[index].cell.push((key, value));
        self.size += 1;

        // if you push to the size limit, expand the size limit by a factor of 2
        if self.size == self.cells.len() {
            // Make a new list and fill it with empty cells
            let mut cells: Vec<Cell<T,W>> = Vec::with_capacity(self.size * 2);

            for _ in 0..self.size*2 {
                cells.push(Cell {cell: Vec::new()});
            }

            // Copy all of the old cells into the new list
            for cell in &mut self.cells {
                for c in cell.cell.drain(..){
                    let key = c.0;
                    let value = c.1;
                    let index = key.hash() % cells.len();
                    cells[index].cell.push((key,value));
                }
            }
            // update the database with the bigger list
            self.cells = cells;
        }
    }

    // returns a list of all of the cells in the Hash database, with both key and value
    fn select_all(&self) -> Vec<&(T,W)>{
        let mut list: Vec<&(T,W)> = Vec::new();
        for cell in &self.cells {
            for c in &cell.cell {
                list.push(c);
            }
        }

        list
    }

    // get the index of a cell in the database by hashing it and using modulo witht the max size
    fn get_index(&self, key: &T) -> usize{
        key.hash() % self.cells.len()
    }

    // get the specified value of a cell by inputting the linked key
    fn get(&self, key: T) -> Option<&W>{
        let index = self.get_index(&key);
        if let Some(item) = self.cells[index].cell.iter().position(|c|c.0 == key ) {
            let value = &self.cells[index].cell[item].1;
            return Some(value);
        }
        None
    }
}

// A main loop to test the functionality of the database
fn main() {
    // Let's you choose what file to write to/read
    let mut input = String::new();
    let mut input_split: Vec<&str>;
    println!("Type in the file you want access to: ");
    stdin().read_line(&mut input);

    let file_path = input.trim();

    let mut test_hash = Hash::<String, String>::load(file_path);

    println!("To get a list of commands, type 'help'");

    let mut program = true;

    while program {
        let mut input= String::new();

        // Keep reading until EOF
        if stdin().read_line(&mut input).unwrap() != 0 {
            // Divide the input into multiple parts, first is the command and then a key and then a value, if those are required
            input_split = input.trim().split_whitespace().collect();
            
            if !input_split.is_empty() {
                match input_split[0] {
                    "insert" => if input_split.len() == 3 {
                        test_hash.insert(input_split[1].to_string(), input_split[2].to_string());
                        test_hash.save(file_path);
                    },
                    "delete" => if input_split.len() == 2 {
                        test_hash.delete(input_split[1].to_string());
                        test_hash.save(file_path);
                    },
                    "get" => if input_split.len() == 2{
                        if let Some(value) = test_hash.get(input_split[1].to_string()){println!("{}", value);}
                    },
                    "list" => if input_split.len() == 1 {
                        println!("{:?}", test_hash.select_all());
                    },
                    "exit" => if input_split.len() == 1 {program = false},
                    "help" => if input_split.len() == 1 {
                        println!("
                        insert <key> <value> || adds an entry, the first value being the id/key for the second 
                        delete <key> || delete an entry that uses the specified key/id 
                        get <key> || prints an entry that uses the specified key/id  
                        list || prints out all entries 
                        exit || exit the program");
                    }
                    _ => println!("Command was input incorrectly"),
                }
            }
        } else {program = false;}
    }
}


