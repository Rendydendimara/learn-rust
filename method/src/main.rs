fn main() {
    init();
}

struct Person {
    name: String,
}

impl Person {
    fn sayHello(&self, name: &str) {
        println!("Hallo {}, saya {}", name, self.name)
    }
}

struct FavoriteFoods(String, String, String);

impl FavoriteFoods {
    fn kuah(satu: String, dua: String, tiga: String) -> FavoriteFoods {
        FavoriteFoods(satu, dua, tiga)
    }
}

fn init() {
    let saya = Person {
        name: String::from("Rendy"),
    };
    let makanan: FavoriteFoods = FavoriteFoods::kuah(
        String::from("Bakso"),
        String::from("Soto"),
        String::from("Mie Ayam"),
    );

    saya.sayHello("Kamu");
    println!(
        "Makanan favorit saya yang berkuah, {}, {}, dan {}",
        makanan.0, makanan.1, makanan.2
    )
}
