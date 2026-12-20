mod arena;
mod code_gen;
mod parser;
mod runtime;
mod token;
mod math;

use crate::arena::Arena;

use crate::code_gen::{Compiler, run_jit};
use crate::parser::ready_code;
use inkwell::AddressSpace;

use crate::runtime::Runtime;
use inkwell::context::Context;
use inkwell::debug_info::DWARFSourceLanguage::C;
use inkwell::types::{BasicMetadataTypeEnum, BasicType, FloatType};

fn main() {
    let mut arena = Arena::new(10000);
    let context = Context::create();
    let mut compiler = Compiler::new(&context, "arm_module");

    let print_type = context.void_type().fn_type(
        &[
            context.i8_type().ptr_type(AddressSpace::default()).into(),
            context.i8_type().ptr_type(AddressSpace::default()).into(),
        ],
        false,
    );
    let cos_type = context.f64_type().fn_type(

        &[context.i8_type().ptr_type(AddressSpace::default()).into(),

         context.f64_type().into(),
],
        false
    );
    let sin_type = context.f64_type().fn_type(

        &[context.i8_type().ptr_type(AddressSpace::default()).into(),

            context.f64_type().into(),
        ],
        false
    );
    let compare_str_type = context.bool_type().fn_type(
        &[
            context.i8_type().ptr_type(AddressSpace::default()).into(),
            context.i8_type().ptr_type(AddressSpace::default()).into(),
            context.i8_type().ptr_type(AddressSpace::default()).into(),
        ],
        false,
    );

    let _ = compiler.module.add_function("print", print_type, None);
    let _ = compiler.module.add_function("sin",sin_type,None);
    let _ = compiler.module.add_function("cos",cos_type,None);
    let _ = compiler
        .module
        .add_function("str_cmp", compare_str_type, None);
    let code_my = r#"




func main() {
    float c_val = cos(math::PI / 3.0)
    if c_val > 0.499999 && c_val < 0.5000000002 {
        print("cos(PI/3) works")
    }

    float c_zero = cos(math::PI / 2.0)
    if c_zero > -0.000000000001 && c_zero < 0.000000000001 {
        print("cos(PI/2) almost zero")
    }

    float c_neg = cos(math::PI)
    if c_neg < -0.999999 && c_neg > -1.000001 {
        print("cos(PI) minus one")
    }

    float s_val = sin(math::PI / 6.0)
    if s_val > 0.499999 && s_val < 0.5000000002 {
        print("sin(PI/6) works")
    }

    float s_one = sin(math::PI / 2.0)
    if s_one > 0.999999 && s_one < 1.000001 {
        print("sin(PI/2) one")
    }

    float s_zero = sin(math::PI)
    if s_zero > -0.000000000001 && s_zero < 0.000000000001 {
        print("sin(PI) almost zero")
    }
}

  "#;
    let stmt = ready_code(&mut arena, code_my);
    println!("{:#?}", stmt);
    compiler.parse_stmts(stmt);
    compiler.module.print_to_stderr();
    run_jit(&compiler.module, &mut Runtime::new());
}
