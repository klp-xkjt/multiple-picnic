use std::rc::{Rc, Weak};
use std::cell::RefCell;
use std::io;

#[derive(Debug)]
struct Person {
    #[allow(dead_code)]
    name: String
}
struct PicnicTable {
    can_hold_members: u32,
    #[allow(dead_code)]
    can_hold_dishes: u32,
    #[allow(dead_code)]
    is_able: bool
}
impl PicnicTable {
    fn new(chd: u32, chm: u32) -> Self {
        Self {
            can_hold_dishes: chd,
            can_hold_members: chm,
            is_able: true
        }
    }
    fn is_table_full(&self, picnic: &Picnic) -> bool {
        if picnic.members.borrow().len() as u32 > self.can_hold_members {
            true
        } else {
            false
        }
    }
}

#[derive(Debug)]
struct Food {
    #[allow(dead_code)]
    name: String
}
impl Food {
    fn new(s: &str) -> Self {
        Self { name: s.to_string() }
    }
}

struct Picnic {
    members: RefCell<Vec<Rc<Person>>>,
    food: RefCell<Vec<Rc<Food>>>,
    picnic_table: RefCell<Weak<PicnicTable>>
}
impl Picnic {
    fn new() -> Self {
        Self {
            members: RefCell::new(vec![]),
            food: RefCell::new(vec![]),
            picnic_table: RefCell::new(Weak::new())
        }
    }
    fn add_members(&self, p: Rc<Person>) {
        if let Some(table) = self.picnic_table.borrow().upgrade() {
            if !table.is_table_full(self) {
                self.members.borrow_mut().push(p);
            } else {
                println!("已满员")
            }
        }
    }
    fn add_dishes(&self, d: Rc<Food>) {
        self.food.borrow_mut().push(d);
    }
    fn set_picnic_table(&self, table: Rc<PicnicTable>) {
        *self.picnic_table.borrow_mut()= Rc::downgrade(&table)
    }
    fn start_picnic(&self) {
        if self.food.borrow().len() < 3 {
            println!("吃的只有 {}, 不够", self.food.borrow().len())
        }
        if self.members.borrow().len() < 2 {
            println!("吃的只有 {}, 不够", self.members.borrow().len())
        }
        println!("开心的野餐！");
    }
}

fn main() {
    println!("==== 多人野餐系统 ====");
    
    let picnic = Rc::new(Picnic::new());
    let person = Person {
        name: String::from("Zhangsan")
    };
    let food = Food::new("薯片");
    let table = Rc::new(PicnicTable::new(8, 6));
    picnic.set_picnic_table(table.clone());
    picnic.add_dishes(Rc::new(food));
    picnic.add_members(Rc::new(person));

    loop {
        println!("\n==== 菜单 ====");
        println!("1. 加入成员");
        println!("2. 添加食物");
        println!("3. 查看野餐状态");
        println!("4. 开始野餐");
        println!("5. 退出");
        print!("请输入选择：");

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let choice = input.trim();

        match choice {
            "1" => {
                println!("请输入成员名字：");
                let mut name = String::new();
                io::stdin().read_line(&mut name).unwrap();
                let name = name.trim().to_string();
                let person = Person {
                    name,
                };
                picnic.add_members(Rc::new(person));
                println!("成员添加成功！");
            }
            "2" => {
                println!("请输入食品名字：");
                let mut food = String::new();
                io::stdin().read_line(&mut food).unwrap();
                let food = food.trim().to_string();
                let food = Food {
                    name: food,
                };
                picnic.add_dishes(Rc::new(food));
                println!("食品添加成功！");
            }
            "3" => {
                let members = picnic.members.borrow();
                let foods = picnic.food.borrow();

                println!("成员数：{}", members.len());
                println!("成员列表：");
                for p in members.iter() {
                    println!("  - {:?}", p);
                }

                println!("食物数：{}", foods.len());
                println!("食物列表：");
                for f in foods.iter() {
                    println!("  - {:?}", f);
                }
            }
            "4" => {
                picnic.start_picnic();
            }
            "5" => {
                println!("再见！");
                break;
            }
            _ => println!("输入错误！")
        }
    }
}
