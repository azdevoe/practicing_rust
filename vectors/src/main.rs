fn main() {
    let mut vec = Vec::new();
    vec.push(1);
    vec.push(2);
    vec.push(4);
    vec.len();
    println!("{:?}",vec[0])
}

fn retEv(vec:Vec<i32>)->Vec<i32>{
    let mut  new_vec  = Vec::new();
    for nu in  vec{
        if nu%2==0{
            new_vec.push(nu);
        }
    } 
    return new_vec;
}
