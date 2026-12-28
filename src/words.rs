//! The seven flowers and the pages between them.
use crate::lands::T2;
/// name, place, colour, petals, what it is about
pub struct Fl {
    pub name: T2,
    pub place: T2,
    pub col: u32,
    pub n: usize,
    pub about: T2,
}
pub const FLOWERS: [Fl; 7] = [
    Fl { name: ("The Red Flower", "Hoa Đỏ"), place: ("Earth", "Đất"), col: 0xe2574c, n: 4, about: ("The dry field has forgotten that it is alive.", "Cánh đồng khô đã quên rằng mình đang sống.") },
    Fl { name: ("The Yellow Flower", "Hoa Vàng"), place: ("Fire", "Lửa"), col: 0xf5b93a, n: 6, about: ("A town of lantern makers who think so much that no lamp burns.", "Thị trấn làm đèn lồng, ai cũng nghĩ nhiều quá nên chẳng ngọn đèn nào cháy.") },
    Fl { name: ("The Green Flower", "Hoa Xanh Lá"), place: ("Water", "Nước"), col: 0x5fae62, n: 10, about: ("A river market where nobody ever has enough.", "Chợ nổi trên sông, nơi không ai thấy đủ bao giờ.") },
    Fl { name: ("The Rose Flower", "Hoa Hồng"), place: ("Wind", "Gió"), col: 0xd9487a, n: 12, about: ("A mountain bridge, and somebody who is afraid to cross.", "Cây cầu trên núi, và một người sợ bước qua.") },
    Fl { name: ("The Blue Flower", "Hoa Xanh Biển"), place: ("Sky", "Bầu trời"), col: 0x4f9fd8, n: 16, about: ("Two villages that only shout. One song needs both.", "Hai ngôi làng chỉ biết hét vào nhau. Một bài hát cần cả hai.") },
    Fl { name: ("The White Flower", "Hoa Trắng"), place: ("Light", "Ánh sáng"), col: 0xf3efe2, n: 2, about: ("A very small door. You cannot go in with a heavy bag.", "Một cánh cửa rất nhỏ. Mang túi nặng thì không vào được.") },
    Fl { name: ("The Flower of a Thousand Petals", "Hoa Ngàn Cánh"), place: ("Home", "Nhà"), col: 0xf7c35a, n: 1000, about: ("Nobody has told us about this one. They only smile.", "Chưa ai kể về bông này. Họ chỉ mỉm cười.") },
];
/// the last place on the map
pub const INSIDE: Fl = Fl { name: ("The Garden Inside", "Khu Vườn Bên Trong"), place: ("You", "Bạn"), col: 0x7fb8e8, n: 7, about: ("Seven flowers want water, and a bow of light around them.", "Bảy bông hoa cần nước, và một vòng ánh sáng che chở.") };
pub const NAMES: [&str; 2] = ["An", "Bách"];
/// ideas for a name: girl, boy
pub const IDEAS: [[&str; 6]; 2] = [["An", "Mai", "Linh", "Lily", "Maya", "Sen"], ["Bách", "Minh", "Nam", "Leo", "Tom", "Khôi"]];
pub const LONGEST: usize = 12;
static ME: std::sync::Mutex<[Option<&'static str>; 2]> = std::sync::Mutex::new([None, None]);
/// the name the player gave to the child
pub fn name_of(girl: bool) -> &'static str {
    ME.lock().unwrap()[!girl as usize].unwrap_or(NAMES[!girl as usize])
}
/// only letters, a blank, - and '
pub fn clean(s: &str) -> String {
    let ok = |c: char| c.is_ascii_alphabetic() || ('\u{c0}'..='\u{17e}').contains(&c) && c != '\u{d7}' && c != '\u{f7}' && c != '\u{149}' || "ƠơƯư -'".contains(c) || ('\u{1ea0}'..='\u{1ef9}').contains(&c);
    s.trim_start().chars().filter(|c| ok(*c)).take(LONGEST).collect()
}
/// one more sign from the keyboard; 8 = delete
pub fn typed(s: &str, c: char) -> String {
    if c == '\u{8}' { let mut s = s.to_string(); s.pop(); s } else if c.is_control() { s.into() } else { clean(&format!("{s}{c}")) }
}
pub fn set_name(girl: bool, s: &str) {
    let s = clean(s).trim().to_string();
    let i = !girl as usize;
    let mut l = ME.lock().unwrap();
    if l[i].unwrap_or(NAMES[i]) != s { l[i] = if s.is_empty() { None } else { Some(Box::leak(s.into_boxed_str())) }; }
}
#[cfg(test)]
#[test]
fn names() {
    assert_eq!(clean("  Nguyễn Hưng 123 <b>"), "Nguyễn Hưng ");
    // Unikey: "Hung", then w
    assert_eq!("Hung\u{8}\u{8}\u{8}ưng".chars().fold(String::new(), |s, c| typed(&s, c)), "Hưng");
    set_name(true, "Đào");
    assert_eq!(name_of(true), "Đào");
    set_name(true, "  ");
    assert_eq!(name_of(true), "An");
}
pub const GUIDES: [T2; 8] = [("", ""), ("Granny", "Bà"), ("Lamp keeper", "Người giữ đèn"), ("Ferrywoman", "Cô lái đò"), ("Shepherd", "Người chăn dê"), ("Postman", "Bác đưa thư"), ("Night watchman", "Ông gác đêm"), ("Granny", "Bà")];
/// one page before each place; {} = the child
pub const CHAPTER: [T2; 8] = [
    ("", ""),
    ("", ""),
    ("Behind the hill lies a town of lantern makers. For a hundred years they have been planning the most beautiful lantern in the world. {} walks in and bumps into a wall. There is not one lamp.", "Sau ngọn đồi có một thị trấn làm đèn lồng. Trăm năm nay họ lên kế hoạch làm chiếc đèn đẹp nhất thế gian. {} vừa bước vào đã đâm sầm vào tường. Chẳng có lấy một ngọn đèn."),
    ("Down the river there is a market on boats. Everybody shouts \"More!\" and the boats sink deeper every day. {} has nothing with them at all. That turns out to be very useful.", "Xuôi dòng sông có một khu chợ nổi. Ai cũng hét \"Nữa! Nữa!\", và thuyền mỗi ngày một chìm sâu. {} thì chẳng mang theo gì. Hoá ra như thế lại rất tiện."),
    ("High in the mountains hangs an old bridge. Three people have been standing in front of it since yesterday. Nobody wants to say why. {} knows that feeling. It lives in the knees.", "Trên núi cao có một cây cầu treo cũ. Ba người đứng trước cầu từ hôm qua. Chẳng ai chịu nói vì sao. {} biết cảm giác ấy. Nó trốn trong đầu gối."),
    ("Two villages sit on two hills. They have been shouting for so long that nobody knows how it began. Even the birds have moved out. In the middle there is a blue flower with its petals over its ears.", "Hai ngôi làng nằm trên hai ngọn đồi. Họ hét vào nhau lâu đến nỗi chẳng ai nhớ vì sao. Chim cũng dọn đi hết. Ở giữa có một bông hoa xanh lấy cánh bịt tai."),
    ("At night the path goes over the clouds. {} finds a bag on their own back. How long has it been there? Five stones are in it. And at the end of the path there is a very small door.", "Ban đêm, con đường đi trên mây. {} bỗng thấy trên lưng mình có một chiếc túi. Nó ở đó từ bao giờ? Trong túi có năm hòn đá. Và cuối con đường là một cánh cửa rất nhỏ."),
    ("{} comes home, ready for the last and hardest work. \"What do I have to do, Granny?\" Granny pours tea. \"Nothing.\" \"And after that?\" \"Then a little more nothing.\"", "{} về nhà, sẵn sàng cho việc cuối cùng và khó nhất. \"Cháu phải làm gì hả bà?\" Bà rót trà. \"Không làm gì cả.\" \"Rồi sau đó ạ?\" \"Thì lại không làm gì thêm chút nữa.\""),
];
/// the last card of each place
pub const LAST: [T2; 8] = [
    ("", ""),
    ("", ""),
    ("The best lantern in the world is the one that burns. {} has a friend now who is made of a hundred small lights.", "Chiếc đèn đẹp nhất thế gian là chiếc đèn đang cháy. {} giờ có một người bạn làm từ trăm ánh đèn nhỏ."),
    ("Whoever has enough can carry a whole market. {} has a friend now who is never in a hurry and always arrives.", "Ai thấy đủ thì cõng được cả một khu chợ. {} giờ có một người bạn chẳng bao giờ vội mà luôn đến nơi."),
    ("Courage is not running ahead. It is staying beside. {} has a friend now who knows every wind by its first name.", "Can đảm không phải là chạy lên trước. Can đảm là ở lại bên cạnh. {} giờ có một người bạn biết tên từng ngọn gió."),
    ("Under every loud word there is a quiet one. {} has a hundred friends now. Or one. They are still talking about it.", "Dưới mỗi lời hét đều có một lời khẽ. {} giờ có trăm người bạn. Hay là một. Chúng vẫn đang bàn."),
    ("The bag was heavy because {} held it tight. The shadow comes along now. It only wanted to be let in.", "Túi nặng là vì {} giữ quá chặt. Từ nay cái bóng đi cùng. Nó chỉ muốn được cho vào thôi."),
    ("All seven are open. They were in the valley all the time, and the valley was never far away. When you are tired, you know the way.", "Cả bảy bông đã nở. Chúng vẫn luôn ở trong thung lũng, và thung lũng chưa bao giờ ở xa. Khi nào mệt, bạn biết đường rồi đấy."),
];
