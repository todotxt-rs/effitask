#[derive(Clone, Debug)]
pub struct Node {
    pub children: Vec<Self>,
    pub filter: String,
    done: u32,
    total: u32,
}

impl Node {
    const SEPARATOR: char = '\\';

    fn new(filter: (String, (u32, u32))) -> Self {
        let (filter, (done, total)) = filter;

        Self {
            children: Vec::new(),
            filter,
            done,
            total,
        }
    }

    fn find(&mut self, filter: &str) -> Option<&mut Self> {
        if self.filter == filter {
            return Some(self);
        }

        for child in &mut self.children {
            if let Some(x) = child.find(filter) {
                return Some(x);
            }
        }

        None
    }

    fn parent(&self) -> String {
        let mut levels: Vec<_> = self.filter.split(Self::SEPARATOR).collect();
        levels.pop();

        levels.join(&Self::SEPARATOR.to_string())
    }

    pub fn title(&self) -> String {
        let mut levels: Vec<_> = self.filter.split(Self::SEPARATOR).collect();

        levels.pop().unwrap_or_default().to_string()
    }

    pub fn progress(&self) -> f64 {
        if self.total() == 0 {
            return 1.;
        }

        self.done() as f64 / self.total() as f64
    }

    pub fn tooltip(&self) -> String {
        format!("{}/{}", self.done(), self.total())
    }

    pub fn is_root(&self) -> bool {
        !self.filter.contains(Self::SEPARATOR)
    }

    fn done(&self) -> u32 {
        self.children.iter().map(Self::done).sum::<u32>() + self.done
    }

    fn total(&self) -> u32 {
        self.children.iter().map(Self::total).sum::<u32>() + self.total
    }
}

#[derive(Debug, Default)]
pub struct Graph {
    pub nodes: Vec<Node>,
}

impl Graph {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from(filters: Vec<(String, (u32, u32))>) -> Self {
        let mut graph = Self::new();

        for filter in filters {
            let node = Node::new(filter);

            graph.append(node);
        }

        graph
    }

    fn append(&mut self, child: Node) -> &mut Node {
        if child.is_root() {
            self.nodes.push(child);
        } else if let Some(node) = self.find(&child.parent()) {
            node.children.push(child);
        } else {
            let parent_data = Node::new((child.parent(), (0, 0)));
            let parent = self.append(parent_data);
            parent.children.push(child);
        }

        self.nodes.last_mut().unwrap()
    }

    fn find(&mut self, filter: &str) -> Option<&mut Node> {
        for node in &mut self.nodes {
            if let Some(x) = node.find(filter) {
                return Some(x);
            }
        }

        None
    }
}
#[cfg(test)]
mod test {
    #[test]
    fn simple() {
        let filters = vec![
            ("Galactica\\Repairs".to_string(), (1, 4)),
            ("PeaceProject".to_string(), (0, 1)),
        ];

        let graph = crate::Graph::from(filters);
        assert_eq!(graph.nodes.len(), 2);
    }

    #[test]
    fn progress() {
        let filters = vec![
            ("Galactica\\Repairs".to_string(), (1, 4)),
            ("PeaceProject".to_string(), (0, 1)),
        ];

        let graph = crate::Graph::from(filters);
        assert_eq!(graph.nodes[0].tooltip(), "1/4");
    }
}
