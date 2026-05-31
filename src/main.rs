use std::io;
use std::fs;
fn load_tasks()->Vec<String>{
    let content=fs::read_to_string("tasks.txt");
    match content{
        Ok(text)=>{
            text.lines().map(|line| line.to_string()).collect()
        }
    Err(_)=>{Vec::new()

    }}
}
fn save_tasks(tasks:&Vec<String>){
    let content=tasks.join("\n");
    fs::write("tasks.txt",content).unwrap();
}
fn main (){
    println!("Welcome to your lightweight cli app:");
    let mut tasks:Vec<String>=load_tasks();
    loop{
        println!("1=>Add task");
        println!("2=>Show tasks");
        println!("3=>Remove task");
        println!("4=>Quit");
        let mut choice:String=String::new();
        io::stdin().read_line(&mut choice).unwrap();
        match choice.trim(){
            "1"=>{
                println!("Enter a task to add:");
                let mut task:String=String::new();
                io::stdin().read_line(&mut task).unwrap();
                let task=task.trim();
                if task.is_empty(){
                    println!("You have not entered anything!");
                    continue;}
                tasks.push(task.to_string());
                save_tasks(&tasks);
                println!("Task added!");
               
            }
        "2"=>{
            if tasks.is_empty(){println!("Your list is empty!");}
            else{
                for(i,item) in tasks.iter().enumerate(){
                    println!("{}:{}",i+1,item);
                }
            }
        }
    "3"=>{println!("Enter the index of the task to remove!");
        let mut i=String::new();
        io::stdin().read_line(&mut i).unwrap();
        let index:usize=match i.trim().parse(){
            Ok(number)=>number,
            Err(_)=>{
                println!("Enter a valid number!");
                continue;
            }
        };
        if index==0||index>tasks.len(){
            println!("Enter a valid index!");
        }else{
            tasks.remove(index-1);
            save_tasks(&tasks);
            println!("The task was successfuly removed!");
        }
    }
"4"=>{
    println!("Goodbye!");
    save_tasks(&tasks);
    break;
}
_=>{
    println!("Enter a valid number!")
}}
    }
}