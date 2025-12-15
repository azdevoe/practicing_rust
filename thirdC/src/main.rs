
struct User{
    name: String,
    age:u8
}

impl User {
    fn display(&self){
            println!("your name is {:?} and your age is {:?}", self.name,self.age)
    }
}
fn main() {
    let user1 = User{
        name: String::from("vengeabce"),
        age: 2
    };
    user1.display();
    let yy:String = String::from("yyy");
    //println!("{:?}",user1.name);
    //get_length(yy);
    println!("{:?}",get_bin(4, "".to_string()));
   // println!("{:?}",reverse("eat".to_string()));
}

fn get_length(stri:String){
    let length = stri.chars().count();
    println!("{:?}",length);
}

fn get_bin(num:u32,mut str:String)->String{
    if num ==0 {
        
        return reverse(str);
    }
    let rem = num%2;
    let new_num = num/2;
    let strRem=rem.to_string();
    str.push_str(&strRem);
    return get_bin(new_num, str);
}

fn reverse(mut str:String)->String{
    if str.len()<=1 {
        return str;
    }
    let word = str.split_off(1);
    return  reverse(word)+&str;
}