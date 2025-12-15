fn main() {
    let mut _s:String = String::from("this is a ");
    let uu:String =   _s.split_off(5);
    let num:u16 = 345;
    
    println!("{_s}");
    println!("{}",uu);

    let v:u8 = 17_u16 as u8;
    println!("{}",v);
}
