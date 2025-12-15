fn main() {

    //rand_shi();
    let tel :String = String::from("letter");

    println!("{:?}",tel.chars())
}
fn fib(num:i32)->i32{
    if(num==1){
        return 1;
    }
    if(num==2){
        return 1;
    }

    return fib(num-2)+fib(num-1)
}
fn is_even(num:i32)->bool{
    if num%2==0{
        return true;
    }
    return false;
}
fn add(a:i32,b:i32)->i32{
    a+b
}

fn rand_shi(){
        let x:i32 = -45;
    let y:u64 = 0;
    println!("signed int: {}",x);
    println!("unsigned int: {}",y);

        let num:u16 = 345;
        let conv = num.to_string();
        println!(" this si teh conv: {conv}");
        let _ff:&str ="bruce" ;
    
    let number:[i32;5] = [1,2,3,4,5];
    println!("{:?}",number);
    println!("{}",number[0]);

    let human :(&str,i32,bool) = ("alice",44,true);
    println!("{:?}",human);

    let sparkle_heart = vec![240, 159, 146, 150];

// We know these bytes are valid, so we'll use `unwrap()`.
        let sparkle_heart = String::from_utf8(sparkle_heart).unwrap();
        println!("{:?}",sparkle_heart);

        let mut testt:String = String::from("testing string ");
        testt.push_str("jkl");
        println!("{testt}");

        let borrower: [i32;2] = [2,4];
        let arr:&[i32;2] = &borrower;
        println!("{:?}",arr[0]);


        let number_slice: &[i32] = &[1,2,3,4];
        println!("{number_slice:?}")

}