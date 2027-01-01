use std::collections::HashMap;


#[derive(Debug, PartialEq)]
pub struct M2ParseTree {
    pub body: Vec<M2Body>,

    pub query_name: String,
    pub query_args: Vec<M2Argument>
}


#[derive(Debug, PartialEq)]
pub enum M2Body{
    Predicate(M2Predicate),
    Fact(M2Fact)
}

#[derive(Debug, PartialEq)]
pub struct M2Predicate {
    pub name: String,
    pub args: Vec<M2Argument>,
    pub body: Vec<(String, Vec<M2Argument>)>
}

#[derive(Debug, PartialEq)]
pub enum M2PredicateArgType {
    NonEnvironment,
    Environment
}

#[derive(Debug, PartialEq)]
pub struct M2Fact {
    pub name: String,
    pub args: Vec<M2Argument>
}

#[derive(Debug, PartialEq, Clone)]
pub enum M2Argument {
    Variable(char),
    Function(char, Box<Vec<M2Argument>>)
}

