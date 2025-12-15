use std::collections::HashMap;

fn main() {
    let uu = vec![
        ("yyy".to_string(),99),
        ("eee".to_string(),88)
    ];
    let yy = convert(uu);
    println!("{:?}",yy)
}

fn convert(uu:Vec<(String,i32)>) -> HashMap<String,i32>{
    let mut rr:HashMap<String,i32> = HashMap::new();
    for tuple in uu{
        rr.insert(tuple.0,tuple.1);
    }
    return rr;
}
