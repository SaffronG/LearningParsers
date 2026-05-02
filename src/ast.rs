use crate::rua_env;

#[derive(Debug, Clone)]
pub enum Chunk {
    Root(Block),
}

#[derive(Debug, Clone)]
pub struct Block {
    pub statements: Vec<Stat>,
    pub ret: Option<RetStat>,
}

#[derive(Debug, Clone)]
pub struct FunctionDef {
    pub name: Option<String>,
    pub params: Vec<Param>,
    pub body: Block,
}

#[derive(Debug, Clone)]
pub enum FunctionCall {
    Normal {
        prefix: Box<PrefixExpr>,
        args: Vec<Expr>,
    },
    Method {
        prefix: Box<PrefixExpr>,
        method: String,
        args: Vec<Expr>,
    },
}

#[derive(Debug, Clone)]
pub struct TableConstructor {
    pub fields: Vec<Field>,
}

#[derive(Debug, Clone)]
pub enum Param {
    Name(String),
    VarArgs, // ...
}

#[derive(Debug, Clone)]
pub enum Field {
    KeyValue { key: Expr, value: Expr }, // [key] = value
    Named { name: String, value: Expr }, // name = value
    Array(Expr),                         // Implicit index (just value)
}

#[derive(Debug, Clone)]
pub enum Var {
    Name(String),
    Field { prefix: PrefixExpr, field: Expr },
    Index { prefix: PrefixExpr, index: Expr },
}

#[derive(Debug, Clone)]
pub enum VarList {
    List(Vec<Var>),
}

#[derive(Debug, Clone)]
pub enum NameList {
    List(Vec<String>),
}

#[derive(Debug, Clone)]
pub enum ExpList {
    List(Vec<Expr>),
}

#[derive(Debug, Clone)]
pub enum RetStat {
    Return(Vec<Expr>),
}

#[derive(Debug, Clone)]
pub enum Stat {
    Assignment {
        targets: Vec<Var>,
        values: Vec<Expr>,
    },
    FunctionCall(FunctionCall),
    FunctionDef(FunctionDef),
    LocalFunctionDef(FunctionDef),
    LocalAssign {
        names: Vec<String>,
        values: Vec<Expr>,
    },
    Break,
    Goto(String),
    Do(Block),
    While {
        condition: Expr,
        body: Block,
    },
    Repeat {
        body: Block,
        condition: Expr,
    },
    If {
        condition: Expr,
        then_block: Block,
        else_block: Option<Block>,
    },
    ForNumeric {
        var: String,
        start: Expr,
        end: Expr,
        step: Option<Expr>,
        body: Block,
    },
    ForGeneric {
        names: Vec<String>,
        iter: Vec<Expr>,
        body: Block,
    },
    Return(Vec<Expr>),
    Label(String),
}

#[derive(Debug, Clone)]
pub enum Expr {
    Nil,
    Boolean(bool),
    Number(f64),
    String(String),
    Binary {
        op: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Unary {
        op: UnaryOp,
        expr: Box<Expr>,
    },
    Paren(Box<Expr>),
    Variable(Box<Var>),
    FunctionDef(FunctionDef),
    Table(TableConstructor),
    VarArgs,
}

#[derive(Debug, Clone)]
pub enum PrefixExpr {
    Var(Box<Var>),
    Function(FunctionCall),
    Expression(Expr),
}

#[derive(Debug, Clone)]
pub enum BinaryOp {
    Add,
    Sub,
    Mult,
    Div,
    Mod,
    Pow,
    Concat,
    Lt,
    Le,
    Ge,
    Gt,
    Eq,
    Ne,
    And,
    Or,
    FloorDiv,
    BitAnd,
    BitOr,
    BitXor,
    ShiftLeft,
    ShiftRight,
}

#[derive(Debug, Clone)]
pub enum UnaryOp {
    Neg,
    Not,
    Len,
    BitNot,
}

#[derive(Clone, Debug)]
pub enum Value {
    Nil,
    Boolean(bool),
    Number(f64),
    String(String),
    //Table(Rc<RefCell<Table>>),
    //Function(Rc<FunctionDef>),
}

fn bin_num<F>(l: Value, r: Value, f: F) -> Vec<Value>
where
    F: Fn(f64, f64) -> Value,
{
    if let (Value::Number(a), Value::Number(b)) = (l, r) {
        vec![f(a, b)]
    } else {
        panic!("Attempt to perfom arithmetic on a non-number!")
    }
}

fn bin_str<F>(l: Value, r: Value, f: F) -> Vec<Value>
where
    F: Fn(String, String) -> Value,
{
    match (l, r) {
        (Value::String(a), Value::String(b)) => vec![f(a, b)],
        (Value::Number(a), Value::String(b)) => vec![f(a.to_string(), b)],
        (Value::String(a), Value::Number(b)) => vec![f(a, b.to_string())],
        _ => panic!("Attempt to concactenate invalid types"),
    }
}

fn bin_eq(l: &Value, r: &Value) -> bool {
    match (l, r) {
        (Value::Nil, Value::Nil) => true,
        (Value::Boolean(a), Value::Boolean(b)) => a == b,
        (Value::Number(a), Value::Number(b)) => a == b,
        (Value::String(a), Value::String(b)) => a == b,
        _ => false,
    }
}

fn is_truthy(v: &Value) -> bool {
    !matches!(v, Value::Nil | Value::Boolean(false))
}

fn eval_expr(expr: &Expr, env: &rua_env::Env) -> Vec<Value> {
    match expr {
        Expr::Number(n) => vec![Value::Number(*n)],
        Expr::String(s) => vec![Value::String(s.clone())],
        Expr::Boolean(b) => vec![Value::Boolean(*b)],
        Expr::Nil => vec![Value::Nil],

        Expr::Binary { op, left, right } => {
            let l = eval_expr(left).into_iter().next().unwrap_or(Value::Nil);
            let r = eval_expr(right).into_iter().next().unwrap_or(Value::Nil);

            match op {
                BinaryOp::Add => bin_num(l, r, |a, b| Value::Number(a + b)),
                BinaryOp::Sub => bin_num(l, r, |a, b| Value::Number(a - b)),
                BinaryOp::Mult => bin_num(l, r, |a, b| Value::Number(a * b)),
                BinaryOp::Div => bin_num(l, r, |a, b| Value::Number(a / b)),
                BinaryOp::Mod => bin_num(l, r, |a, b| Value::Number(a % b)),
                BinaryOp::Pow => bin_num(l, r, |a, b| Value::Number(a.powf(b))),

                BinaryOp::Concat => bin_str(l, r, |a, b| Value::String(a + &b)),

                BinaryOp::Eq => vec![Value::Boolean(bin_eq(&l, &r))],
                BinaryOp::Ne => vec![Value::Boolean(!bin_eq(&l, &r))],

                BinaryOp::Lt => bin_num(l, r, |a, b| Value::Boolean(a < b)),
                BinaryOp::Le => bin_num(l, r, |a, b| Value::Boolean(a <= b)),
                BinaryOp::Gt => bin_num(l, r, |a, b| Value::Boolean(a > b)),
                BinaryOp::Ge => bin_num(l, r, |a, b| Value::Boolean(a >= b)),

                BinaryOp::And => vec![if is_truthy(&l) { r } else { l }],
                BinaryOp::Or => vec![if is_truthy(&l) { l } else { r }],

                _ => panic!("Unimplemented operator: {:?}", op),
            }
        }

        _ => panic!("Unknown or unimplemented expression type: {:?}", expr),
    }
}

fn eval_stat(stat: &Stat, env: &rua_env::Env) -> Option<Vec<Value>> {
    match stat {
        Stat::Assignment { targets, values } => {
            let variables: Vec<Value> = values.iter().flat_map(|m| eval_expr(v, env)).collect();
            for (t, v) in targets.iter().zip(values) {
                assign_variable(t, v, env);
            }
            None
        }
        _ => panic!("Unknown or unimplemented stat type: {:?}", stat),
    }
}

fn assign_variable(target: &Var, value: &Expr, env: &rua_env::Env) -> Option<Vec<Value>> {
    for v in eval_expr(value, env) {}
    None
}

fn eval_block(block: &Block) -> Vec<Value> {
    match block {
        _ => panic!("Unknown or unimplemented block type: {:?}", block),
    }
}

fn eval_function_def(function: &FunctionDef) -> Vec<Value> {
    match function {
        _ => panic!("Unknown or unimplemented function type: {:?}", function),
    }
}

fn eval_function_call(function: &FunctionCall) -> Vec<Value> {
    match function {
        _ => panic!("Unknown or unimplemented function type: {:?}", function),
    }
}

fn eval_var(variable: &Var) -> Vec<Value> {
    match variable {
        _ => panic!("Unknown or unimplemented variable type: {:?}", variable),
    }
}
