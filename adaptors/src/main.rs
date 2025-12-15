use std::collections::HashMap;

fn main() {
    let mut hass: HashMap<String,i32>= HashMap::new();
    hass.insert("k".to_string(), 44);
    let ii = hass.iter_mut();
    for (key,value) in ii {
        *value+=10;
        println!("{}:{}",key,value);
    }

    let bb:Vec<i32> =  vec![1,2,3,4];
    let _uu = filter_double(bb);
}
fn filter_double(arr:Vec<i32>)->Vec<i32>{
     let its = arr.iter();
    let iter2 = its.filter(|x|*x%2==0);
    let doub = iter2.map(|x| x*2);
    let new_v = doub.collect();
    return new_v;
}

// consuming adaptors means you dont have access to the iterator(its variable) again
//   let its = bb.iter();
//     let su:i32 = its.sum();
//     println!("{su}");
//iterator adaptor is an adaptor that creates another iterator eg map,filter

//map
    // let its = bb.iter();
    // let iter2 = its.map(|x|x+1);
    // for tt in iter2{
    //     println!("{:?}",tt)
    // }

    //filter     let iter2 = its.filter(|x|*x%2==0);

//the original vector will be intact in both cases

//iterating over hashmap
//we could use the regular method(but with destructuring )
//    for (key,value) in hass {
//         println!("{}:{}",key,value)
//     }

//we could use iter
    // hass.insert("k".to_string(), 44);
    // let ii = hass.iter();
    // for (key,value) in ii {
    //     println!("{}:{}",key,value)
    // }

    //we could use iter_mut()
//    let ii = hass.iter_mut();
//     for (key,value) in ii {
//         *value+=10;
//         println!("{}:{}",key,value);
//     }