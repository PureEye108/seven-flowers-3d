//! A friendly guide for new players: what to do next, and where. It looks at the world and finds the next step.
//! {do}, {sit} and {jump} become the key on a computer and the name of the round button on a phone.
use crate::earth_sim::{self as es, Song, World};
use crate::lands::*;
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Goal {
    pub say: T2,
    pub at: Option<f32>,
    /// which round button helps here: 0 sit, 1 do, 2 jump
    pub btn: Option<usize>,
}
fn g(at: Option<f32>, btn: Option<usize>, en: &'static str, vi: &'static str) -> Goal {
    Goal { say: (en, vi), at, btn }
}
/// the first steps, one after another
pub const FIRST: [T2; 4] = [
    ("Walk: press the arrow keys or W A D. Or hold the mouse where you want to go.", "Đi: bấm phím mũi tên hoặc W A D. Hoặc giữ chuột ở nơi muốn đến."),
    ("Look around: hold the right mouse button and move it. Or press Q and R.", "Nhìn quanh: giữ chuột phải rồi kéo. Hoặc bấm Q và R."),
    ("Follow the little lights to Granny and press {do}. She knows a lot.", "Đi theo những đốm sáng đến chỗ bà rồi bấm {do}. Bà biết nhiều lắm."),
    ("Now sit down: press {sit} and stay for eight seconds. Breathe slowly. This makes a tired head fresh again.", "Giờ hãy ngồi xuống: bấm {sit} và ngồi yên tám giây. Thở thật chậm. Đầu óc mệt sẽ tỉnh táo lại."),
];
pub const FIRST_TOUCH: [T2; 2] = [
    ("Walk: put your left thumb on the picture and push it the way you want to go.", "Đi: đặt ngón cái trái lên màn hình rồi đẩy về hướng muốn đến."),
    ("Look around: draw with a finger on the right half of the picture.", "Nhìn quanh: vuốt một ngón tay ở nửa bên phải màn hình."),
];
fn nearest(me: f32, l: impl Iterator<Item = f32>) -> Option<f32> {
    l.min_by(|a, b| (a - me).abs().total_cmp(&(b - me).abs()))
}
const TIRED: (&str, &str) = ("Your head is tired. Press {sit} and sit quietly for a while.", "Đầu óc mệt rồi. Bấm {sit} và ngồi yên một lát.");
const HUNGRY: (&str, &str) = ("Your legs are tired. Eat something at the next tree: press {do}.", "Chân mỏi rồi. Ăn chút gì ở cái cây gần nhất: bấm {do}.");
const FLOWER_: (&str, &str) = ("Everything is done. Go to the flower and press {sit}. Stay until it opens.", "Mọi việc xong rồi. Đến bên bông hoa rồi bấm {sit}. Ngồi yên đến khi hoa nở.");
pub fn earth(w: &World, saw: bool) -> Goal {
    let me = w.p.x;
    if w.mind < 38. { return g(None, Some(0), TIRED.0, TIRED.1); }
    if w.body < 26. {
        if let Some(x) = nearest(me, (0..4).filter(|k| w.fruit[*k] <= 0.).map(|k| es::TREES[k])) { return g(Some(x), Some(1), HUNGRY.0, HUNGRY.1); }
    }
    if !w.petals[0] {
        let next = w.rub.iter().filter(|r| r.st == 0).min_by(|a, b| (a.x - me).abs().total_cmp(&(b.x - me).abs()));
        if w.carried() == 4 || next.is_none() { return g(Some(es::CART), None, "The basket is full. Take it to the green cart.", "Giỏ đầy rồi. Mang ra xe đẩy màu xanh."); }
        let r = next.unwrap();
        if r.z > 0. { return g(Some(r.x), Some(2), "Something hangs in this tree. Stand below it and press {jump}.", "Có thứ gì mắc trên cây này. Đứng bên dưới rồi bấm {jump}."); }
        return g(Some(r.x), None, "Clean the meadow. Walk over the rubbish, and it goes into your basket.", "Dọn đồng cỏ. Cứ đi qua rác là rác vào giỏ.");
    }
    if !w.petals[1] {
        if saw || w.sit.is_none() && w.holes[es::WATER] { return g(Some(es::CRACKS[es::WATER]), Some(1), "You have seen the water. Dig there: press {do}.", "Bạn thấy nước rồi. Đào ở đó: bấm {do}."); }
        return g(Some(es::CRACKS[2]), Some(0), "Water sleeps under one of five cracks. Go there, sit for ten seconds, and look into the ground.", "Dưới một trong năm khe nứt có nước. Đến đó ngồi mười giây rồi nhìn xuống lòng đất.");
    }
    if !w.petals[2] {
        if let Some(x) = nearest(me, (0..5).filter(|k| w.soil[*k] == 0).map(|k| es::SOIL[k])) { return g(Some(x), Some(1), "Plant a seed in the soft soil on the hill: press {do}.", "Gieo hạt vào chỗ đất mềm trên đồi: bấm {do}."); }
        if w.bucket == 0 { return g(Some(es::CRACKS[es::WATER]), Some(1), "The seeds are thirsty. Fill the bucket at the spring: press {do}.", "Hạt đang khát. Múc đầy xô ở mạch nước: bấm {do}."); }
        let x = nearest(me, (0..5).filter(|k| w.soil[*k] == 1).map(|k| es::SOIL[k]));
        return g(x, Some(1), "Give water to the seeds: press {do}.", "Tưới nước cho hạt: bấm {do}.");
    }
    if !w.petals[3] {
        return match w.song {
            Song::Idle => g(Some(es::DRUM), Some(1), "Beat the drum: press {do}. Then listen to the stones.", "Gõ trống: bấm {do}. Rồi lắng nghe những viên đá."),
            Song::Show(_) => g(None, None, "Listen, and watch which stones light up.", "Lắng nghe, và nhìn xem viên đá nào sáng lên."),
            Song::You(_) => g(None, None, "Your turn. Touch the stones in the same order.", "Đến lượt bạn. Chạm vào các viên đá theo đúng thứ tự."),
        };
    }
    g(Some(es::FLOWER - 90.), Some(0), FLOWER_.0, FLOWER_.1)
}
pub fn land(w: &Land) -> Goal {
    let me = w.p.x;
    let n = w.n;
    if w.mind < 38. && !w.swim && n != 7 && w.sit.is_none() { return g(None, Some(0), TIRED.0, TIRED.1); }
    if w.body < 26. && w.follow.is_none() && n != 6 && !w.fruit.is_empty() {
        if let Some(x) = nearest(me, (0..w.fruit.len()).filter(|k| w.fruit[*k] <= 0.).map(|k| FRUIT[n][k])) { return g(Some(x), Some(1), HUNGRY.0, HUNGRY.1); }
    }
    match n {
        _ if w.all() => {}
        2 => {
            if w.flame > 0. {
                if w.flame < 0.3 { return g(None, Some(0), "The flame is getting small. Press {sit} and sit with it.", "Ngọn lửa nhỏ dần. Bấm {sit} và ngồi với nó."); }
                let x = nearest(me, (0..6).filter(|k| w.hung[*k] && !w.lit[*k]).map(|k| HOUSES[k]));
                return g(x, Some(1), "Carry the flame to a dark lantern and press {do}. Walk calmly.", "Mang lửa đến chiếc đèn còn tối rồi bấm {do}. Đi từ tốn thôi.");
            }
            if w.hung.iter().all(|h| *h) { return g(Some(OVEN), Some(1), "Take a small flame from the oven: press {do}.", "Xin một ngọn lửa nhỏ ở lò: bấm {do}."); }
            if w.fold.is_some() { return g(None, Some(1), "Press {do} when the red light is in the green middle. Three times.", "Bấm {do} khi đốm đỏ ở giữa vùng xanh. Ba lần."); }
            let left = (0..6).filter(|k| !w.hung[*k]).count().min(3);
            let made = w.carry.iter().filter(|c| **c >= 10).count();
            let paper = w.carry.len() - made;
            if paper == 0 && made > 0 && (made >= left || me < 1600. || me > 2300.) {
                let x = nearest(me, (0..6).filter(|k| !w.hung[*k] && w.fitting(*k).is_some()).map(|k| HOUSES[k]));
                return g(x, Some(1), "Hang the lantern on a house: press {do}. Sit near the houses to see which one each house dreams of.", "Treo đèn lên một ngôi nhà: bấm {do}. Ngồi gần nhà sẽ thấy nhà ấy mơ chiếc đèn nào.");
            }
            if w.carry.len() >= left || paper > 0 && (me - BENCH).abs() < 120. { return g(Some(BENCH), Some(1), "Take the paper to the table and press {do}.", "Mang giấy ra bàn rồi bấm {do}."); }
            let s = (0..3u8).find(|s| (0..6).filter(|k| !w.hung[*k]).take(3).filter(|k| w.want[*k] == *s).count() > w.carry.iter().filter(|c| **c == *s || **c == 10 + *s).count()).unwrap_or(0);
            return g(Some(PAPER[s as usize]), Some(1), "Take paper for the lanterns: press {do}. You can carry three.", "Lấy giấy làm đèn: bấm {do}. Mang được ba tờ.");
        }
        3 => {
            if let Some(c) = w.carry.first().filter(|_| w.carry.len() == 3 || w.stock.iter().all(|s| s.is_empty())) {
                if *c > 4 { return g(Some(boat(POT)), Some(1), "Vegetables go into the big pot: press {do}.", "Rau củ cho vào nồi to: bấm {do}."); }
                let x = w.need.iter().position(|n| n == c).map(|k| boat(NEEDY[k]));
                return g(x, Some(1), "Somebody needs what you carry. Jump to this boat with {jump}, then press {do}.", "Có người đang cần thứ bạn mang. Nhảy sang thuyền này bằng {jump}, rồi bấm {do}.");
            }
            let x = nearest(me, (0..4).filter(|k| !w.stock[*k].is_empty()).map(|k| boat(HEAVY[k])));
            return g(x, Some(1), "This boat is too heavy. Jump over with {jump} and take something: press {do}.", "Thuyền này nặng quá. Nhảy sang bằng {jump} rồi lấy bớt đồ: bấm {do}.");
        }
        4 => {
            if w.on_bridge() && (w.warning() || w.blowing() > 0.) { return g(None, Some(0), "The wind is coming. Press {sit} and let it blow over you.", "Gió sắp đến. Bấm {sit} để gió thổi qua đầu."); }
            if let Some(k) = w.follow {
                if w.pals[k].scared || w.pals[k].heart < 0.25 { return g(Some(w.pals[k].x), Some(0), "Your friend is afraid. Go close and sit down together: press {sit}.", "Bạn mình đang sợ. Đến gần rồi cùng ngồi xuống: bấm {sit}."); }
                return g(Some(CLIFF.1 + 130.), None, "Walk over the bridge together. Not too fast, your friend wants to stay beside you.", "Cùng nhau qua cầu. Đừng nhanh quá, bạn mình muốn đi bên cạnh.");
            }
            if !w.petals[0] {
                if !w.carry.contains(&1) { return g(Some(WOOD), Some(1), "The bridge has holes. Take boards from the wood pile: press {do}.", "Cầu thủng rồi. Lấy ván ở đống gỗ: bấm {do}."); }
                let x = (0..4).find(|k| !w.mended[*k]).map(|k| GAPS[k] - 60.);
                return g(x, Some(1), "Put the board into the hole: press {do}.", "Lắp ván vào chỗ thủng: bấm {do}.");
            }
            if !w.petals[1] {
                if !w.carry.contains(&2) { return g(Some(CHIMEBOX), Some(1), "Take the wind chimes from the basket: press {do}.", "Lấy chuông gió trong giỏ: bấm {do}."); }
                let x = (0..3).find(|k| !w.chime[*k]).map(|k| POSTS[k]);
                return g(x, Some(1), "Hang a wind chime on the post: press {do}.", "Treo chuông gió lên cột: bấm {do}.");
            }
            let x = (0..3).find(|k| !w.pals[*k].over).map(|k| w.pals[k].x);
            return g(x, Some(1), "Somebody is afraid of the bridge. Go there and press {do}.", "Có người sợ qua cầu. Đến đó rồi bấm {do}.");
        }
        5 => {
            if w.msg == 1 { return g(None, Some(0), "This word is angry. Sit down with it until it becomes soft: press {sit}.", "Lời này đang giận. Ngồi với nó đến khi dịu lại: bấm {sit}."); }
            if w.round < 4 {
                return if w.msg == 0 { g(Some(ELDER[w.round % 2]), Some(1), "This village wants to say something. Take the message: press {do}.", "Làng này có điều muốn nói. Nhận lời nhắn: bấm {do}.") } else { g(Some(ELDER[1 - w.round % 2]), Some(1), "Now bring the soft words to the other village: press {do}.", "Giờ mang lời đã dịu sang làng bên kia: bấm {do}.") };
            }
            if let Some(x) = nearest(me, (0..5).filter(|k| w.birds[*k].st != 2).map(|k| PERCH[k])) { return g(Some(x - 190. * (x - me).signum()), Some(0), "The bird is shy. Stop a few steps before it, press {sit}, and wait. It comes to you.", "Chú chim nhát lắm. Dừng lại trước vài bước, bấm {sit} rồi chờ. Chim sẽ tự đến."); }
            if w.play.is_some() { return g(None, None, "Listen to the song. One note is missing.", "Nghe bài hát đi. Thiếu mất một nốt."); }
            return if w.ask { g(Some(POTS[1]), Some(1), "Which pot has the missing note? The song goes up and comes down the same way. Press {do} at a pot.", "Chum nào có nốt còn thiếu? Bài hát đi lên thế nào thì đi xuống thế ấy. Bấm {do} ở một chiếc chum.") } else { g(Some(WELL), Some(1), "The well knows an old song. Press {do} and listen.", "Giếng nhớ một bài hát cũ. Bấm {do} rồi lắng nghe.") };
        }
        6 => {
            if let Some(k) = (0..5).find(|k| !w.gone[*k]) {
                if w.soft[k] >= 1. { return g(Some(MEMO[k]), Some(1), "The old story is soft now. Let it go: press {do}.", "Chuyện cũ đã dịu rồi. Buông nó xuống: bấm {do}."); }
                return g(Some(MEMO[k]), Some(0), "Sit down beside this old story and only look at it: press {sit}. Do not throw the stone.", "Ngồi xuống bên chuyện cũ này và chỉ nhìn thôi: bấm {sit}. Đừng ném đá.");
            }
            return g(Some(DOORS[4] - 50.), Some(1), "The bag is empty. Go to the small door and press {do}.", "Túi rỗng rồi. Đến bên cánh cửa nhỏ rồi bấm {do}.");
        }
        _ => {
            let x = (0..6).find(|k| w.come[*k] == 0.).map(bed);
            return g(x, Some(0), "Sit beside this flower for a moment: press {sit}. An old friend may come.", "Ngồi bên bông hoa này một lát: bấm {sit}. Biết đâu bạn cũ sẽ đến.");
        }
    }
    g(Some(FLOWER[n] - 90.), Some(0), FLOWER_.0, FLOWER_.1)
}
#[cfg(test)]
mod tests {
    use super::*;
    /// a player who only does what the guide says: walks to the light and presses the button
    fn obey(gl: Goal, x: f32, z: f32, n: usize, sit: Option<f32>, busy: bool, stop: bool, t: f32) -> es::In {
        let mut i = es::In::default();
        let tick = (t * 60.) as i32;
        if let Some(s) = sit {
            // gets up when the guide wants something else
            i.sit = s > 10.5 && (gl.btn != Some(0) || gl.at.map(|a| (a - x).abs() > 100.).unwrap_or(false)) || s > 22. && n != 7;
            return i;
        }
        if busy { return i; }
        if let Some(to) = gl.at {
            if (to - x).abs() > 22. {
                i.dir = (to - x).signum();
                i.dz = ((es::side(n, x + i.dir * 30.) - z) / 25.).clamp(-1., 1.);
                return i;
            }
        }
        match gl.btn { Some(0) => i.sit = stop, Some(1) => i.act = stop && tick % 20 == 0, Some(2) => i.jump = tick % 30 == 0, _ => {} }
        i
    }
    #[test]
    fn whoever_follows_the_guide_opens_the_red_flower() {
        for s in 1..8 {
            let mut w = World::new(s * 991);
            let mut saw = false;
            while w.t < 1500. && !w.open {
                saw |= w.sit.map(|q| q > 10.5).unwrap_or(false) && (w.p.x - es::CRACKS[2]).abs() < 500.;
                let gl = earth(&w, saw);
                let mut i = obey(gl, w.p.x, w.z, 1, w.sit, w.air || w.doing.is_some() || w.nap > 0., w.speed() < 25., w.t);
                if let Song::You(k) = w.song { if w.sit.is_none() && w.petals[2] && gl.at.is_none() && gl.btn.is_none() && w.lit[w.seq[k]] < 0.2 && (w.t * 60.) as i32 % 30 == 0 { i = es::In { stone: Some(w.seq[k]), ..Default::default() }; } }
                w.step(&i);
                w.ev.clear();
            }
            assert!(w.open, "seed {s}: stuck at {} with {:?} saw {saw} {:?}", w.p.x, w.petals, earth(&w, saw));
            println!("guide, place 1: {:.0} s", w.t);
        }
    }
    #[test]
    fn whoever_follows_the_guide_opens_every_flower() {
        for n in 2..=7 {
            for s in 1..6 {
                let mut w = Land::new(n, s * 991);
                while w.t < 1800. && !w.open {
                    let gl = land(&w);
                    let mut i = obey(gl, w.p.x, w.z, n, w.sit, w.air || w.doing.is_some() || w.nap > 0., w.speed() < 25., w.t);
                    if w.air { i.dir = w.fx; }
                    // what every player sees: a hole in front means jump, the light in the green means press
                    if i.dir != 0. && !w.swim && !w.air && w.under(w.p.x + i.dir * 16.).is_none() { i.jump = true; }
                    if let Some(f) = w.fold { i = es::In { act: f.ph.sin().abs() < 0.14 && f.flash <= 0., ..Default::default() }; }
                    if w.follow.is_some() && i.dir > 0. && w.pals[w.follow.unwrap()].x < w.p.x - 80. { i.dir = 0.; }
                    if n == 5 && w.ask && w.sit.is_none() && w.mind >= 38. && w.doing.is_none() { let x = POTS[w.tune[w.hole] as usize]; i = if (x - w.p.x).abs() > 20. { es::In { dir: (x - w.p.x).signum(), dz: ((es::side(5, w.p.x) - w.z) / 25.).clamp(-1., 1.), ..Default::default() } } else { es::In { act: (w.t * 60.) as i32 % 20 == 0, ..Default::default() } }; }
                    // stands in front of the thing, not beside it
                    if w.sit.is_none() && !i.sit && i.dir == 0. && (es::side(n, w.p.x) - w.z).abs() > 14. && !w.air && w.fold.is_none() { i = es::In { dz: (es::side(n, w.p.x) - w.z).signum() * 0.5, ..Default::default() }; }
                    w.step(&i);
                    w.ev.clear();
                }
                assert!(w.open, "place {n} seed {s}: stuck at {} {:?} carry {:?} {:?}", w.p.x, w.petals, w.carry, land(&w));
                if s == 1 { println!("guide, place {n}: {:.0} s", w.t); }
            }
        }
    }
}
