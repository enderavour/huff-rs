use std::cmp::PartialOrd;

pub struct PriorityQueue<T>
{
    arr: Vec<T>,
    capacity: i64,
    size: i64
}

impl<T: PartialOrd + Clone + Default> PriorityQueue<T>
{
    pub fn new(size: i64) -> Self
    {
        let v_arr = vec![T::default(); size as usize];
        PriorityQueue {
            arr: v_arr,
            capacity: size,
            size: 0
        }
    }

    pub fn size(&self) -> i64
    {
        self.size
    }

    pub fn heapify(&mut self, i: i64)
    {
        let mut smallest = i;
        let left = 2 * i + 1;
        let right = 2 * i + 2;

        if left < self.size && self.arr[left as usize] < self.arr[smallest as usize]
        {
            smallest = left;
        }

        if right < self.size && self.arr[right as usize] < self.arr[smallest as usize]
        {
            smallest = right;
        }

        

        if smallest != i
        {
            self.arr.swap(i as usize, smallest as usize);
            self.heapify(smallest);
        }
    }

    pub fn build_heap(&mut self, arr: &Vec<T>)
    {
        self.capacity = arr.len() as i64;
        self.size = self.capacity;
        self.arr = arr.clone();

        for i in (0..=(self.size / 2 - 1)).rev()
        {
            self.heapify(i);
        }
    }

    pub fn insert(&mut self, val: T)
    {
        if self.size == self.capacity
        {
            self.capacity *= 2;
            self.arr.resize_with(self.capacity as usize, Default::default);
        }

        self.size += 1;
        let mut i = self.size - 1;
        self.arr[i as usize] = val;

        while i != 0 
        {   
            let parent = (i - 1) / 2;
            if self.arr[parent as usize] <= self.arr[i as usize] { break; }
            self.arr.swap(i as usize, parent as usize);
            i = parent;
        }
    }

    pub fn extract_min(&mut self) -> Option<T>
    {
        if self.size <= 0
        {
            return None;
        }
        if self.size == 1
        {
            self.size -= 1;
            return Some(self.arr[0].clone());
        }

        let root = self.arr[0].clone();
        self.arr[0] = self.arr[(self.size - 1) as usize].clone();
        self.size -= 1;

        self.heapify(0);
        Some(root)
    }
}