fn main()
{

let mut balance: i32 = 100;
let mut transaction_log = String::new();
let mut history = Vec::new();

println!("Итоговый баланс: {}", balance);
    println!("История транзакций:\n{}", transaction_log);

    while balance >= 20 {
        balance = spend_money(balance, &mut transaction_log, &mut history);

    }

    let mut sum = 0;
for amount in &history {
    sum += amount;
}

println!("ИТОГО МЫ ВМЕСТЕ ПОТРАТИЛИ: {}", sum);
   println!("--- МОЙ ЗОЛОТОЙ, СМОТРИ СЮДА ---");
    println!("Остаток дэнэг: {}", balance);
    println!("Вай, что в журнале написано:\n{}", transaction_log); // ВОТ ЭТО ГЛАВНОЕ!
    
}

fn spend_money(balance: i32, transaction_log: &mut String, history: &mut Vec<i32>) -> i32 
{

  match balance {
        // Когда сотка в кармане — ты мой самый главный гость!
        100 => {
            transaction_log.push_str("ВАЙ! ВИП клиент зашел, 20 списали!\n");
            history.push(20);
            balance - 20
            
        },
        // Если еще есть на что хинкали купить (больше 20)
        n if n >= 20 => {
            transaction_log.push_str("Обычный списаний сделал: 20\n");
            history.push(20);
            balance - 20
        },
        // Когда в кармане ветер гуляет
        _ => {
            transaction_log.push_str("Эээ, зачэм пришел? Дэнги нэту, иди работай!\n");
            balance
        }
        }

}