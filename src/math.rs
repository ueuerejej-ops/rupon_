pub const MY_PI: f64 = 3.14159265358979323846264338327950288_f64;
pub(crate)

fn cos_math(mut x: f64)->f64{
    let mut result = 1.0;
    let mut sign = -1.0;

    for n in 1..=12{


        let num1  = x.powi(2*n as i32);
        let num2 = factorial(2*n as i64);
        result += sign* (num1/num2);
        sign = -sign;
    }
    result
}
fn factorial(x: i64)->f64{
    let mut sum  = 1.0;
    for n  in 2..=x{
        sum = sum*n as f64
    }
    sum
}

pub fn sin_math(x:f64)->f64{
     cos_math((MY_PI/2.0)-x)

}
