use super::*;
use crate::math::MY_PI;
impl<'src, 'arena> Parser<'src, 'arena> {
    pub(super) fn check_expr(&mut self, tipe: Type) -> *mut Expr<'src> {
        let expr = self.parse_expr();

        unsafe {
            match (tipe.clone(), &*expr) {
                (Type::Int, Expr::Num(_)) => expr,
                (Type::Bool, Expr::Bool(_)) => expr,
                (Float, Expr::Float(_)) => expr,
                (Float, Expr::PI(_)) => expr,
                (Float, Expr::Id(name)) => {
                    let var = self.current_local.lookup_by_name(name);
                    if var != None {
                        if var.unwrap().tipe == Float {
                            expr
                        } else {
                            panic!("invalid type")
                        }
                    } else {
                        let var_gl = self.global.lookup_by_name(name);

                        if var_gl.unwrap().tipe == Float {
                            expr
                        } else {
                            panic!("invalid type")
                        }
                    }
                }
                (Type::Bool, Expr::Id(name)) => {
                    let var = self.current_local.lookup_by_name(name).unwrap();

                    if var.tipe == Type::Bool {
                        expr
                    } else {
                        panic!("invalid type")
                    }
                }
                (Type::Bool, Expr::Func(func)) => {
                    let func = self.funcs.iter().find(|f| f.name == func.name).unwrap();
                    if func.ty == Some(FunType::Bool) {
                        expr
                    } else {
                        panic!("invalid type")
                    }
                }

                (Type::Int, Expr::Id(name)) => {
                    let var = self.current_local.lookup_by_name(name);
                    if var == None {
                        let gl = self.global.lookup_by_name(name).unwrap();
                        if gl.tipe == Type::Int {
                            expr
                        } else {
                            panic!("invalid type")
                        }
                    } else {
                        if var.unwrap().tipe == Type::Int {
                            expr
                        } else {
                            panic!("invalid type")
                        }
                    }
                }
                (Float, Expr::Binary(_, _, _, t)) => {
                    if t.clone() != Float {
                        panic!("wrong binary type")
                    } else {
                        expr
                    }
                }
                (Type::Int, Expr::Binary(_, _, _, t)) => {
                    if t.clone() != Type::Int {
                        panic!("wrong binary type")
                    } else {
                        expr
                    }
                }
                (Type::Int, Expr::Func(func)) => {
                    let func = self.funcs.iter().find(|f| f.name == func.name);
                    if func.unwrap().ty == Some(FunType::Int) {
                        expr
                    } else {
                        panic!("invalid type")
                    }
                }

                (Type::Str, Expr::Str(_)) => expr,
                (Type::Str, Expr::Id(name)) => {
                    let var = self.current_local.lookup_by_name(name);
                    if var != None {
                        if var.unwrap().tipe == Type::Str {
                            expr
                        } else {
                            panic!("invalid type")
                        }
                    } else if var == None {
                        let var_gl = self.global.lookup_by_name(name);
                        if var_gl.unwrap().tipe == Type::Str {
                            expr
                        } else {
                            panic!("invalid type")
                        }
                    } else {
                        panic!("cannot find var")
                    }
                }
                (Float, Expr::Func(func)) => {
                    let func = self.funcs.iter().find(|f| f.name == func.name);
                    if func.unwrap().ty == Some(FunType::Float) {
                        expr
                    } else {
                        panic!("inviled type")
                    }
                }

                (Type::Char, Expr::Func(func)) => {
                    let func = self.funcs.iter().find(|f| f.name == func.name);
                    if func.unwrap().ty == Some(FunType::Char) {
                        expr
                    } else {
                        panic!("inviled type")
                    }
                }
                (Type::Char, Expr::Char(_)) => expr,
                (Type::Char, Expr::Id(name)) => {
                    let var = self.current_local.lookup_by_name(name);
                    if var != None {
                        if var.unwrap().tipe == Type::Char {
                            expr
                        } else {
                            panic!("invalid type")
                        }
                    } else {
                        let var_gl = self.global.lookup_by_name(name);
                        if var_gl.unwrap().tipe == Type::Char {
                            expr
                        } else {
                            panic!("invalid type")
                        }
                    }
                }
                (Type::Str, Expr::Func(func)) => {
                    let func = self.funcs.iter().find(|f| f.name == func.name);
                    if func.unwrap().ty == Some(FunType::Str) {
                        expr
                    } else {
                        panic!("invalid type")
                    }
                }

                _ => {
                    panic!("invalid type{:?}{:?}", &*expr, tipe)
                }
            }
        }
    }

    fn parse_primary_for_bianry(&mut self) -> *mut Expr<'src> {
        let token = self.advance();

        match token {
            Token::Number(val) => expr_add(self.arena, Expr::Num(val)),
            Token::False => expr_add(self.arena, Expr::Bool(false)),
            Token::Math => {
                if self.current() == Token::DoubleColon {
                    self.advance();
                    if self.current() == Token::PI_MATH {
                        self.advance();
                        expr_add(self.arena, Expr::PI(MY_PI))
                    } else {
                        panic!("nothing like that")
                    }
                } else {
                    panic!()
                }
            }
            Token::True => expr_add(self.arena, Expr::Bool(true)),
            Token::CharValue(val) => expr_add(self.arena, Expr::Char(val)),
            Token::FloatValue(val) => expr_add(self.arena, Expr::Float(val)),
            Token::Identifier(name) => {
                if self.current() == Token::Lparen {
                    self.advance();
                    let func = self.parse_call_for_expr(name);
                    self.arena.alloc_expr(Expr::Func(func))
                } else {
                    self.arena.alloc_expr(Expr::Id(name))
                }
            }
           Token::Mines=>{
            match self.current(){
                Token::FloatValue(f)=>{
                    self.advance();
                    expr_add(self.arena,Expr::Float(-f))
                }
                Token::Number(n)=>{
                    self.advance();
                    expr_add(self.arena,Expr::Num(-n))
                }
                Token::Math=>{
                    self.advance();
                    self.advance();
                    match self.current() {
                      Token::PI_MATH=> {self.advance(); expr_add(self.arena, Expr::PI(MY_PI))},
                        _=>panic!()
                    }
                }

                _=>{println!("{:?}",self.current()); panic!()},
            }
           },

            Token::String(str) => expr_add(self.arena, Expr::Str(str)),

            Token::Lparen => {
                let expr = self.parse_expr();

                if self.current() != Token::Rparen {
                    panic!("Expected ')'");
                }
                self.advance();

                expr
            }

            _ => panic!("error {:?}", token),
        }
    }

    pub(super) fn parse_expr(&mut self) -> *mut Expr<'src> {
        let mut left = self.parse_term();
        let left_safe = unsafe { &*(left) }.clone();
        let left_type = self.get_type_out_expr(left_safe);
        while matches!(self.current(), Token::Mines | Token::Add) {
            let op = match self.advance() {
                Token::Add => BinaryOp::Add,
                Token::Mines => BinaryOp::Sub,
                _ => unreachable!(),
            };

            let right = self.parse_term();
            let right_safe = unsafe { &*(right) };
            let right_type = self.get_type_out_expr(right_safe.clone());
            if left_type.clone() != right_type {
                panic!("wrong binary")
            }

            let expr = Expr::Binary(left, op, right, left_type.clone());
            left = expr_add(self.arena, expr);
        }
        left
    }

    fn parse_term(&mut self) -> *mut Expr<'src> {
        let mut left = self.parse_primary_for_bianry();
        let left_safe = unsafe { &*(left) };
        let type_binary = self.get_type_out_expr(left_safe.clone());

        while matches!(self.current(), Token::Mul | Token::Div) {
            let op = match self.advance() {
                Token::Mul => BinaryOp::Mul,
                Token::Div => BinaryOp::Div,
                _ => unreachable!(),
            };

            let right = self.parse_primary_for_bianry();
            if type_binary != self.get_type_out_expr(unsafe { &*(right) }.clone()) {
                panic!("wrong binary")
            }

            let expr = Expr::Binary(left, op, right, type_binary.clone());
            left = expr_add(self.arena, expr);
        }

        left
    }

    pub(super) fn get_type_out_expr(&mut self, expr: Expr<'src>) -> Type {
        match expr {
            Expr::Num(_) => Type::Int,
            Expr::Bool(_) => Type::Bool,
            Expr::Str(_) => Type::Str,
            Expr::PI(_) => Float,
            Expr::Binary(_, _, _, t) => t,

            Expr::Func(f)=>{
                let f_find = self.funcs.iter().find(|fu| fu.name == f.name).unwrap().clone();
               match f_find.ty.clone().unwrap().clone() {
                   FunType::Int=>Type::Int,
               FunType::Bool=>Type::Bool,
                   FunType::Float=>Float,
                 FunType::Str=>Type::Str,
                   FunType::Char=>Type::Char,
                   _ =>{println!("{:?}", f_find.ty.unwrap());panic!("function didnt have return ")}
               }
            }
            Expr::Float(_) => Float,
            Expr::Id(name) => {
                let var = self.current_local.lookup_by_name(name);
                if var == None {
                    let gl = self.global.lookup_by_name(name);
                    gl.unwrap().tipe
                } else {
                    var.unwrap().tipe
                }
            }

            _ => panic!(),
        }
    }
}
