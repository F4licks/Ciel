use dialoguer::{theme::ColorfulTheme, MultiSelect, Confirm};
use std::collections::HashMap;
use sysinfo::{ProcessRefreshKind, RefreshKind, System};



pub fn nullify() {
    // Инициализация сбора данных
    let sys = System::new_with_specifics(RefreshKind::nothing().with_processes(ProcessRefreshKind::everything()));

    // пустой список
    let mut process_list: Vec<(String, sysinfo::Pid, String)> = Vec::new();

    for (pid, process) in sys.processes() {
        let name = process.name().to_string_lossy().into_owned();
        let display = format!("{} PID:{}", name, pid);
        process_list.push((display, *pid, name));
    }

    let items: Vec<&str> = process_list.iter().map(|(d, _, _)| d.as_str()).collect();
    let selected = MultiSelect::with_theme(&ColorfulTheme::default())
        .with_prompt("Выберете процессы для завершения")
        .items(&items)
        .interact()
        .unwrap();
    if selected.is_empty() {
        println!("Список пуст выход");
        return;
    }

    let mut to_kill: HashMap<String, Vec<sysinfo::Pid>> = HashMap::new();

    for idx in &selected {
        let (_, pid, name) = &process_list[*idx];
        to_kill
            .entry(name.clone()).or_default().push(*pid);
    }
    println!("\nБудут завершенны следующие процессы: ");
    for (name, pids) in &to_kill {
        for pid in pids {
            println!(" {} PID:{}", name, pid);
        }
    }
    let confirm = Confirm::with_theme(&ColorfulTheme::default())
        .with_prompt("Завершить?")
        .default(false)
        .interact()
        .unwrap();

    if !confirm {
        println!("Отменяю");
        return;
    }

    let mut killed = 0;
    let mut failed = 0;

    for (name, pids) in &to_kill {
        for pid in pids {
            if let Some(process) = sys.process(*pid) {
                match process.kill() {
                    true => {
                        println!("☑ {} PID: {}", name, pid);
                        killed += 1;
                    }
                    false => {
                        println!("☒ {} PID: {}", name, pid);
                        failed += 1;
                    }
                }
            } else {
                println!("☒ {} PID: {}", name, pid);
                failed += 1;
            }
        }
    }

    println!("\n Операция завершина 💯 \n Итог Завершинох: {}, Ошибок: {}", killed, failed)
}