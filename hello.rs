fn main(){
    let mut _s:String = String::from("this is a ");
    let num:u32 = 4;
    let num  = num +1;
    let isTrue:bool = true;
    if isTrue{
        println!("this is me testing");
    }
    
    _s.push_str("string");
    println!("{} and number {}",_s,num);

}
