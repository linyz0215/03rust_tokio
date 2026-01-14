use anyhow::Result;
use tokio::sync::mpsc;
use std::thread;
use std::time::Duration;

#[tokio::main]

async fn main() -> Result<()> {
    let (tx,rx) = mpsc::channel(32);
    let handleworker = worker(rx);
    tokio::spawn(async move {//线程池
        let mut i = 0;
        loop {
            i += 1;
            println!("Send task: {i}!");
            tx.send(format!("task {i}")).await?;
        }
        #[allow(unreachable_code)]
        Ok::<(), anyhow::Error>(())
    });

    handleworker.join().unwrap();
    Ok(())
}

fn worker(mut rx: mpsc::Receiver<String>) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        while let Some(s) = rx.blocking_recv() {
            let ret = expensive_blocking_task(s);
            println!("Result: {}", ret);
        }
    })
}

fn expensive_blocking_task(name: String) -> String {
    thread::sleep(Duration::from_millis(800));
    name
}
