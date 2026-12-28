// Сводка по проектам рабочей области
struct Project {
    name: &'static str,
    files: usize,
    modified: usize,
}

impl Project {
    fn summary(&self) -> String {
        let saved = self.files - self.modified;
        format!("{} · сохранено {saved} из {}", self.name, self.files)
    }
}

fn main() {
    let project = Project {
        name: "Monnid Studio",
        files: 48,
        modified: 3,
    };

    println!("{}", project.summary());
    if project.modified > 0 {
        println!("Есть изменения в проекте {}", project.name);
    }
}
