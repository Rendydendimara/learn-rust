fn main() {
    println!("Hello, world!");
    AboutMe();
}

struct Rendy {
    hobby: String,
    age: u8,
    favorit_foods: [String; 3],
}

fn AboutMe() {
    let mut me = Rendy {
        hobby: String::from("Touring"),
        age: 24,
        favorit_foods: [
            String::from("Gado-gado"),
            String::from("Soto"),
            String::from("Bakso"),
        ],
    };

    me.age = 25;

    PrintMe(&me);
}

fn PrintMe(me: &Rendy) {
    println!("Hobi saya {}", me.hobby);
    println!("Umur saya {} tahun", me.age);
    println!("Makanan kesukaan saya {:?}", me.favorit_foods);
}
