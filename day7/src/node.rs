#[derive(Debug)]
pub struct  Node {
    value: i64,
    children: Vec<Node>
}

impl Node {
    pub fn new(value: i64) -> Self {
        Node {
            value: value,
            children: Vec::new()
        }
    }

    pub fn add_child(&mut self, child: Node) {
        self.children.push(child)
    }

    pub fn children(&self) -> &Vec<Node>{
        &self.children
    }

    pub fn value(&self) -> i64 {
        self.value
    }

    // Returns the leaf nodes of all branches under the current node
    pub fn get_leaves(&self) -> Vec<i64> {
        let mut leaves: Vec<i64> = Vec::new();
        if self.children().len() > 0 {
            for child in self.children() {
                let mut child_leaves = child.get_leaves();
                leaves.append(&mut child_leaves);
            }
            return leaves;
        }
        else {
            return vec![self.value]
        }
    }
}
