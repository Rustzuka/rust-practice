use std::sync::mpsc;
use std:: thread;

fn main(){
    let (tx, rx) = mpsc::channel();
    let tx_2 = tx.clone();

thread::spawn(move||{
    tx.send("Rice").unwrap();
    tx.send("Beans").unwrap();
});

thread::spawn(move||{
    tx_2.send("Stew").unwrap();
    tx_2.send("Fish").unwrap();
});


for received in rx {
    println!("{}", received);
};
}