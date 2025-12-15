use std::collections::HashMap;
fn main() {
    // let ii:String = String::from("transe");
    // for i in 1..=ii.chars().count(){
    //     println!("{}",i);
    // }

    // let stra: [i32;5] = [100,2,3,5,6];
    // for itm in stra{
    //     println!("{:?}", itm);
    // }
    // let mut  tt = ii.chars().count();
    // while tt<10{
    //     println!("i am vengance");
    //     tt+=1;
    // }

    // loop{
    //     println!("{tt}");
    //     if tt==15{
    //         break
    //     }
    //     tt+=1
    // }

    // let mut i = 0;
    // while i<5{
    //     println!("{i}");
    //     i += 1
    // }

    // let mut  u = 0;
    // for i in 5..=15 {
    //     println!("{i}")
    // }

    // loop {
    //     if u==40{
    //         break;
    //     }
    //     println!("{u}");
    //     u+=5
    // }

        let uu = ("yyy".to_string(),99);
    
    let mut users:HashMap<String,i32> = HashMap::new();
    users.insert(String::from("veng"), 33);
    users.insert("gance".to_string(),55);

    // for user in &users{
    //     println!("{:?}",user);
    // }

   // println!("{:?}",vec);
    println!("{:?}",  users.contains_key("veng"));
    println!("{:?}",users);
    let gg = "veng".to_string();
    rr(users, &gg);


}


fn rr(map:HashMap<String,i32>,key:&String){
    let ii: Option<&i32> = map.get(key);
    match ii {
        Some(word)=> println!("the word exists {}",word),
        None=> println!("doesnt exist")
    }
}