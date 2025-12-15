fn main() {
    let mut uu: Vec<i32> = vec![1,2,3,4];
    uu.push(6);
    for num in uu{
        println!("{num}");
    }
 
}

//when we use .iter() it is immutable; so we still have access to the vector
//   let it = uu.iter();
//     for num in it{
//         println!("{}",num);
//     }
//     println!("{:?}",uu);


// iter_mut() is mutable but you still have access to the original vector but it has already been modified
//    let itm = uu.iter_mut();

//     for itm in uu {
//         *itm =*itm +2;
//     }
//     println!("{:?}",uu)
  
//into_iter() is immutable and you dont have access to the original vector;a regular for to loop an array uses into_iter()
//   let it = uu.iter();
//     for num in it{
//         println!("{}",num);
//     }
