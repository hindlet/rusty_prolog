use std::ops::{Index, IndexMut};

// trait aliases are experimental :(
// trait HeapContentsType = Copy + PartialEq;


#[derive(PartialEq, Debug)]
pub struct Heap<T: Copy + PartialEq> {
    contents: Vec<T>,
    top: usize
}


impl<T: Copy + PartialEq> Heap<T> {
    pub fn new() -> Self {
        Heap {
            contents: Vec::new(),
            top: 0
        }
    }

    /// return the top of the heap
    pub fn top(&self) -> usize {
        self.top
    }

    /// add an item and return the address it was added at
    pub fn add(&mut self, item: T) -> usize {
        self.contents.push(item);
        let r = self.top;
        self.top += 1;
        r
    }

    pub fn from_vec(vec: Vec<T>) -> Self {
        Heap {
            top: vec.len(),
            contents: vec
        }
    }

    pub fn get_contents(&self) -> &Vec<T> {
        &self.contents
    }
}

impl<T: Copy + PartialEq> Index<usize> for Heap<T> {
    type Output = T;
    fn index(&self, index: usize) -> &Self::Output {
        &self.contents[index]
    }
}

impl<T: Copy + PartialEq> IndexMut<usize> for Heap<T> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.contents[index]
    }
}