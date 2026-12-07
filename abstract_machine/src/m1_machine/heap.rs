use std::ops::{Index, IndexMut};



pub struct Heap<T: Copy> {
    contents: Vec<T>,
    top: usize
}


impl<T: Copy> Heap<T> {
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
}

impl<T: Copy> Index<usize> for Heap<T> {
    type Output = T;
    fn index(&self, index: usize) -> &Self::Output {
        &self.contents[index]
    }
}

impl<T: Copy> IndexMut<usize> for Heap<T> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.contents[index]
    }
}