//! Места за кромкой леса: типы, опасность, направление и добыча каждой локации.

/// Типы мест вокруг города.
pub const LOC_KINDS: [&str; 7] = ["Озеро", "Рудник", "Рыбное место", "Стан", "Бор", "Пещера", "Подземелье"];
pub const DANGER: [&str; 3] = ["спокойно", "опасно", "смертельно"];
pub const LOC_COUNT: usize = 24;
/// Место за кромкой леса: имя, тип, опасность (0..2), км от города, направление и добыча [уголь, дерево, еда, сталь, камни].
pub struct Loc {
    pub name: &'static str,
    pub kind: u8,
    pub danger: u8,
    pub dist: f32,
    pub angle: f32,
    pub loot: [f32; 5],
}
pub const LOCS: [Loc; LOC_COUNT] = [
    Loc { name: "Тихое озеро", kind: 0, danger: 0, dist: 1.4, angle: 0.4, loot: [0.0, 10.0, 40.0, 0.0, 0.0] },
    Loc { name: "Кривой рудник", kind: 1, danger: 1, dist: 1.9, angle: 1.1, loot: [30.0, 0.0, 0.0, 18.0, 30.0] },
    Loc { name: "Рыбачья заводь", kind: 2, danger: 0, dist: 2.2, angle: 1.9, loot: [0.0, 0.0, 55.0, 0.0, 0.0] },
    Loc { name: "Старый стан", kind: 3, danger: 0, dist: 2.6, angle: 2.6, loot: [10.0, 45.0, 10.0, 8.0, 0.0] },
    Loc { name: "Еловый бор", kind: 4, danger: 0, dist: 1.6, angle: 3.3, loot: [0.0, 55.0, 15.0, 0.0, 0.0] },
    Loc { name: "Мшистая пещера", kind: 5, danger: 1, dist: 3.1, angle: 3.9, loot: [35.0, 0.0, 0.0, 22.0, 20.0] },
    Loc { name: "Студёный ключ", kind: 0, danger: 0, dist: 2.8, angle: 4.6, loot: [0.0, 0.0, 45.0, 0.0, 0.0] },
    Loc { name: "Заброшенная шахта", kind: 1, danger: 1, dist: 3.4, angle: 5.2, loot: [45.0, 0.0, 0.0, 26.0, 0.0] },
    Loc { name: "Бобровая запруда", kind: 2, danger: 0, dist: 3.0, angle: 5.9, loot: [0.0, 20.0, 60.0, 0.0, 0.0] },
    Loc { name: "Пепелище", kind: 3, danger: 1, dist: 3.8, angle: 0.9, loot: [20.0, 30.0, 0.0, 15.0, 0.0] },
    Loc { name: "Горелый лес", kind: 4, danger: 0, dist: 2.4, angle: 2.2, loot: [0.0, 65.0, 0.0, 0.0, 0.0] },
    Loc { name: "Ледяной грот", kind: 5, danger: 1, dist: 4.2, angle: 4.2, loot: [30.0, 0.0, 0.0, 30.0, 0.0] },
    Loc { name: "Зеркальное озеро", kind: 0, danger: 1, dist: 4.8, angle: 5.6, loot: [0.0, 0.0, 70.0, 0.0, 0.0] },
    Loc { name: "Глубокий рудник", kind: 1, danger: 1, dist: 5.1, angle: 0.2, loot: [70.0, 0.0, 0.0, 40.0, 0.0] },
    Loc { name: "Тихая заводь", kind: 2, danger: 0, dist: 4.4, angle: 1.5, loot: [0.0, 0.0, 65.0, 0.0, 0.0] },
    Loc { name: "Охотничья стоянка", kind: 3, danger: 0, dist: 5.6, angle: 3.0, loot: [0.0, 40.0, 40.0, 10.0, 0.0] },
    Loc { name: "Вековой бор", kind: 4, danger: 1, dist: 3.6, angle: 4.9, loot: [0.0, 90.0, 0.0, 0.0, 0.0] },
    Loc { name: "Сырая пещера", kind: 5, danger: 1, dist: 5.9, angle: 2.7, loot: [40.0, 0.0, 0.0, 35.0, 0.0] },
    Loc { name: "Тёмное озеро", kind: 0, danger: 1, dist: 6.4, angle: 4.5, loot: [0.0, 0.0, 85.0, 0.0, 0.0] },
    Loc { name: "Ржавый рудник", kind: 1, danger: 2, dist: 6.8, angle: 5.3, loot: [60.0, 0.0, 0.0, 55.0, 0.0] },
    Loc { name: "Затопленный склеп", kind: 6, danger: 2, dist: 5.5, angle: 1.0, loot: [80.0, 50.0, 60.0, 50.0, 0.0] },
    Loc { name: "Каменный лабиринт", kind: 6, danger: 2, dist: 7.2, angle: 3.6, loot: [60.0, 80.0, 40.0, 80.0, 0.0] },
    Loc { name: "Ледяная крепость", kind: 6, danger: 2, dist: 8.1, angle: 4.8, loot: [70.0, 60.0, 80.0, 90.0, 0.0] },
    Loc { name: "Провал", kind: 6, danger: 2, dist: 9.0, angle: 2.0, loot: [120.0, 120.0, 120.0, 120.0, 0.0] },
];
