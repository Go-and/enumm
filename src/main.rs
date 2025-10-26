// Мы создадим перечисление (enum) в Rust, которое будет представлять различные состояния чего-либо.
// Например, состояния заказа: Created, Processing, Shipped, Delivered, Cancelled.

// Перечисления в Rust позволяют определить тип, который может быть одним из нескольких вариантов.
// Каждый вариант может иметь связанные с ним данные (или не иметь).

// Давайте создадим enum для состояний заказа и затем используем его в функции.

// Кроме того, мы реализуем для нашего перечисления несколько методов.

// Вот пример использования перечислений (enum) в Rust с подробными комментариями:


// Объявление перечисления для статусов заказа
#[derive(Debug)] // Автоматически реализуем трейт Debug для печати
enum OrderStatus {
    // Варианты перечисления:
    Pending,    // Простой вариант без данных
    Processing, // Еще один простой вариант
    Shipped,    // Вариант без дополнительных данных
    Delivered(String), // Вариант с прикрепленными данными (строка доставки)
    Cancelled { reason: String }, // Вариант с именованными полями
}

// Методы для enum реализуются через блок impl
impl OrderStatus {
    // Метод для получения описания статуса
    fn describe(&self) -> &str {
        // match позволяет обработать все варианты enum
        match self {
            OrderStatus::Pending => "Заказ ожидает обработки",
            OrderStatus::Processing => "Заказ в процессе сборки",
            OrderStatus::Shipped => "Заказ отправлен",
            OrderStatus::Delivered(_) => "Заказ доставлен",
            OrderStatus::Cancelled { .. } => "Заказ отменен",
        }
    }

    // Метод для проверки, является ли статус завершенным
    fn is_completed(&self) -> bool {
        matches!(
            self,
            OrderStatus::Delivered(_) | OrderStatus::Cancelled { .. }
        )
    }
}

fn main() {
    // Создание экземпляров enum
    let status1 = OrderStatus::Pending;
    let status2 = OrderStatus::Delivered("Доставлен в пункт выдачи".to_string());
    let status3 = OrderStatus::Cancelled {
        reason: "Покупатель отменил заказ".to_string(),
    };

    // Использование методов
    println!("Статус 1: {}", status1.describe());
    println!("Статус 2: {}", status2.describe());
    println!("Статус 3: {}", status3.describe());

    println!("Завершен ли статус 1: {}", status1.is_completed());
    println!("Завершен ли статус 2: {}", status2.is_completed());

    // Извлечение данных из вариантов
    if let OrderStatus::Delivered(details) = &status2 {
        println!("Детали доставки: {}", details);
    }

    // Обработка всех возможных вариантов
    process_status(status1);
    process_status(status2);
    process_status(status3);
}

// Функция, демонстрирующая полное сопоставление с образцом
fn process_status(status: OrderStatus) {
    match status {
        OrderStatus::Pending => {
            println!("▶️ Отправляем уведомление о начале обработки");
        }
        OrderStatus::Processing => {
            println!("🔧 Собираем заказ на складе");
        }
        OrderStatus::Shipped => {
            println!("🚚 Отслеживаем отправление");
        }
        OrderStatus::Delivered(details) => {
            println!("✅ Доставка завершена: {}", details);
        }
        OrderStatus::Cancelled { reason } => {
            println!("❌ Заказ отменен по причине: {}", reason);
        }
    }
}
// Ключевые особенности enum в Rust:
// Варианты с данными:

// Delivered(String) — содержит строку

// Cancelled { reason: String } — содержит именованные поля

// Сопоставление с образцом (pattern matching):

// match должен обрабатывать все возможные варианты

// if let для проверки одного варианта

// Методы через impl:

// Как и для структур, можно добавлять методы

// matches! для удобных проверок

// Преимущества:

// Типобезопасность — компилятор проверяет обработку всех случаев

// Экономия памяти — размер enum определяется наибольшим вариантом

// Может использоваться в match выражениях

// Дополнительный пример с Option и Result:
// rust
// // Стандартные enum Rust
// fn example_std_enums() {
//     // Option<T> - может содержать значение или отсутствовать
//     let some_value: Option<i32> = Some(42);
//     let none_value: Option<i32> = None;

//     // Result<T, E> - для обработки ошибок
//     let ok_result: Result<i32, String> = Ok(42);
//     let err_result: Result<i32, String> = Err("Ошибка".to_string());

//     // Обработка Option
//     match some_value {
//         Some(x) => println!("Получено значение: {}", x),
//         None => println!("Значение отсутствует"),
//     }

//     // Обработка Result
//     match ok_result {
//         Ok(x) => println!("Успех: {}", x),
//         Err(e) => println!("Ошибка: {}", e),
//     }
// }
// Enums в Rust особенно полезны для:

// Моделирования состояний

// Обработки ошибок

// Создания DSL (предметно-ориентированных языков)

// Реализации древовидных структур данных


