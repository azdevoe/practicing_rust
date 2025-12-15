enum Shape{
    Circle(f32),
    Rectangle(f32,f32)
}

fn main() {
    println!("Hello, world!");
    
    let my_shape = Shape::Rectangle(4.9,5.0);
    println!("{}",shape(my_shape));
}

fn shape(theShape:Shape)->f32{
    match theShape{
        Shape::Rectangle(l,b)=>l*b,
        Shape::Circle(r)=>3.142*r*r
    }
}
