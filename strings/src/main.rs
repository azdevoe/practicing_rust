use std::array;

fn main() {
    let name :String = String::from("Bruce wayne");
    let arr = [1,23,4];
    let yyy = &arr[0..1];
    println!("{:?}",yyy);
    println!("{}",first_word(&name));
}
fn first_word(word:&String)->&str{
    let mut index = 0;
    for (_,str) in word.chars().enumerate(){
        if str == ' '  {
            break;
        }
        index+=1;
    }
    return &word[0..index];
}

// how do we slice an array