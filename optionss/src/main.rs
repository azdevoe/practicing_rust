fn main() {
    let check = find_a(String::from("bdul"));
    match check {
        Some(value)=>println!("a exists at index {} ",value),
        None => println!("a not found")
    }
    println!("a exists times");
}

fn find_a(word:String)->Option<i32>{
    for(index,charac) in word.chars().enumerate(){
        if charac == 'a'{
            return Some(index as i32);
        }
    }
            return None;

}
