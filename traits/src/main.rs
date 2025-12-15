pub trait Summery {
    fn summerize(&self)->String;
}

struct User{
    name:String,
}

impl Summery for User {
    fn summerize(&self)->String {
        return  self.name.clone();
    }
}
fn main() {
    let user = User{
        name: "slim shady".to_string()
    };
    println!("Hi! my name {}",user.name);
    println!("{}",notify(&user))
}

//traits as parameters
fn notify (item: &impl  Summery)->String{
    return "this is a string".to_string();
}