use std::fs;
fn main() {
    let reading = fs::read_to_string("../../note.txt");
    match reading{
        Ok(file_c)=> println!("{:?}",file_c),
        Err(error)=> println!("failed to read file: {:?}", error)
    }
    println!("Hello, world!");
}
