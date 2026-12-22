//! Перевод интерфейса: русский — исходный язык, плюс английский, немецкий и украинский.
//! Ключ словаря — русская строка: `tr("Меню")` находит перевод, а неизвестная строка
//! возвращается как есть, поэтому непереведённые шаблоны не ломают интерфейс.
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Ru = 0,
    En = 1,
    De = 2,
    Uk = 3,
}

static CUR: AtomicU8 = AtomicU8::new(0);

pub const ALL: [Lang; 4] = [Lang::Ru, Lang::En, Lang::De, Lang::Uk];

pub fn get() -> Lang {
    match CUR.load(Ordering::Relaxed) {
        1 => Lang::En,
        2 => Lang::De,
        3 => Lang::Uk,
        _ => Lang::Ru,
    }
}

pub fn set(l: Lang) {
    CUR.store(l as u8, Ordering::Relaxed);
}

/// Короткий код языка: ru, en, de, uk.
pub fn code(l: Lang) -> &'static str {
    match l {
        Lang::Ru => "ru",
        Lang::En => "en",
        Lang::De => "de",
        Lang::Uk => "uk",
    }
}

pub fn from_code(s: &str) -> Option<Lang> {
    match s.trim().to_lowercase().as_str() {
        "ru" | "russian" | "русский" => Some(Lang::Ru),
        "en" | "english" => Some(Lang::En),
        "de" | "deutsch" | "german" => Some(Lang::De),
        "uk" | "ua" | "ukrainian" | "українська" => Some(Lang::Uk),
        _ => None,
    }
}

/// Надпись на кнопке выбора языка.
pub fn label(l: Lang) -> &'static str {
    match l {
        Lang::Ru => "РУ",
        Lang::En => "EN",
        Lang::De => "DE",
        Lang::Uk => "УК",
    }
}

/// Перевод русской строки. Неизвестная строка возвращается без изменений.
pub fn tr(ru: &'static str) -> &'static str {
    let l = get();
    if l == Lang::Ru {
        return ru;
    }
    for &(r, en, de, uk) in TABLE {
        if r == ru {
            return match l {
                Lang::En => en,
                Lang::De => de,
                Lang::Uk => uk,
                Lang::Ru => ru,
            };
        }
    }
    ru
}

/// Перевод строки с подстановкой: `trf("Склад держит до {0}", &[&cap])`.
/// Шаблон с `{0}`, `{1}` ... лежит в TABLE, значения подставляются по порядку.
pub fn trf(ru: &str, args: &[String]) -> String {
    let mut out = TABLE.iter()
        .find(|(r, ..)| *r == ru)
        .map(|&(_, en, de, uk)| match get() {
            Lang::Ru => ru.to_string(),
            Lang::En => en.to_string(),
            Lang::De => de.to_string(),
            Lang::Uk => uk.to_string(),
        })
        .unwrap_or_else(|| ru.to_string());
    for (i, a) in args.iter().enumerate() {
        out = out.replace(&format!("{{{i}}}"), a);
    }
    out
}

/// Перевод строки, собранной в рантайме: имена мест и шаблоны журнала приходят как `String`,
/// где `tr(&'static str)` уже не работает.
pub fn trs(ru: &str) -> String {
    trf(ru, &[])
}

/// (русский, English, Deutsch, Українська)
#[rustfmt::skip]
static TABLE: &[(&str, &str, &str, &str)] = &[
    // --- оболочка и меню ---
    ("Frostbound", "Frostbound", "Frostbound", "Frostbound"),
    ("Последний генератор", "The Last Generator", "Der letzte Generator", "Останній генератор"),
    ("Мир замёрз. Продержитесь 60 дней.", "The world has frozen. Survive 60 days.", "Die Welt ist erfroren. Halte 60 Tage durch.", "Світ замерз. Протримайтеся 60 днів."),
    ("Продолжить", "Continue", "Fortsetzen", "Продовжити"),
    ("Новая игра", "New game", "Neues Spiel", "Нова гра"),
    ("Начать игру", "Start game", "Spiel starten", "Почати гру"),
    ("Обучение", "Tutorial", "Tutorial", "Навчання"),
    ("Игра по сети", "Multiplayer", "Netzwerkspiel", "Гра по мережі"),
    ("Сетевая игра…", "Multiplayer…", "Netzwerkspiel…", "Мережева гра…"),
    ("В меню", "Back to menu", "Zum Menü", "До меню"),
    ("Меню", "Menu", "Menü", "Меню"),
    ("Игра по сети на двоих", "Two-player co-op", "Netzwerkspiel zu zweit", "Гра по мережі на двох"),
    ("Вы вместе управляете одним городом.", "You run one city together.", "Ihr leitet gemeinsam eine Stadt.", "Ви разом керуєте одним містом."),
    ("Создать игру", "Host game", "Spiel erstellen", "Створити гру"),
    ("Отключиться", "Disconnect", "Trennen", "Відключитися"),
    ("Назад", "Back", "Zurück", "Назад"),
    ("или подключитесь к другу:", "or join a friend:", "oder tritt einem Freund bei:", "або підключіться до друга:"),
    ("IP друга, например 192.168.1.5", "Friend's IP, e.g. 192.168.1.5", "IP des Freundes, z. B. 192.168.1.5", "IP друга, наприклад 192.168.1.5"),
    ("Подключиться", "Connect", "Verbinden", "Підключитися"),
    ("Друг подключён", "Friend connected", "Freund verbunden", "Друг підключений"),
    ("Друг в игре", "Friend is in the game", "Freund spielt mit", "Друг у грі"),
    ("● онлайн", "● online", "● online", "● онлайн"),
    ("Назовите этот адрес другу. Вы в одной сети Wi-Fi или LAN.", "Give this address to your friend. You are on the same Wi-Fi or LAN.", "Gib diese Adresse deinem Freund. Ihr seid im selben WLAN oder LAN.", "Назвіть цю адресу другу. Ви в одній мережі Wi-Fi або LAN."),
    ("Если друг не подключается, разрешите игре доступ", "If your friend cannot connect, allow the game", "Wenn der Freund sich nicht verbinden kann, erlaube dem Spiel", "Якщо друг не підключається, дозвольте грі доступ"),
    ("Правая кнопка — поворот · колесо — масштаб", "Right mouse — rotate · wheel — zoom", "Rechte Taste — drehen · Rad — zoomen", "Права кнопка — поворот · колесо — масштаб"),
    ("Стрелки — сдвиг · Tab — управление · Пробел — пауза", "Arrows — pan · Tab — control · Space — pause", "Pfeile — verschieben · Tab — Verwaltung · Leertaste — Pause", "Стрілки — зсув · Tab — керування · Пробел — пауза"),
    // --- верхняя панель и карточка города ---
    ("Управление", "Control", "Verwaltung", "Керування"),
    ("База", "Base", "Basis", "База"),
    ("Статистика базы и уровни построек · N", "Base stats and building levels · N", "Basisstatistik und Gebäudestufen · N", "Статистика бази та рівні будівель · N"),
    ("Надежда", "Hope", "Hoffnung", "Надія"),
    ("Недовольство", "Unrest", "Unmut", "Невдоволення"),
    ("Генератор", "Generator", "Generator", "Генератор"),
    ("Выкл", "Off", "Aus", "Вимк"),
    ("Обыч.", "Normal", "Normal", "Звич."),
    ("Усил.", "Boost", "Stark", "Підсил."),
    ("Макс.", "Max", "Max", "Макс."),
    ("Огонь не разведён", "No fire lit", "Kein Feuer entfacht", "Вогонь не розведено"),
    ("Генератор холоден: огонь не разведён", "Generator is cold: no fire lit", "Generator kalt: kein Feuer entfacht", "Генератор холодний: вогонь не розведено"),
    ("Генератор встал: нет угля", "Generator stopped: out of coal", "Generator steht: keine Kohle", "Генератор став: немає вугілля"),
    ("Голод: еда закончилась", "Hunger: out of food", "Hunger: kein Essen mehr", "Голод: їжа закінчилася"),
    ("Холодно: растёт число больных", "Cold: more people fall ill", "Kalt: immer mehr Kranke", "Холодно: більше хворих"),
    ("Лютый мороз: люди гибнут", "Bitter frost: people are dying", "Starker Frost: Menschen sterben", "Лютий мороз: люди гибнуть"),
    ("Температура снаружи", "Outdoor temperature", "Außentemperatur", "Температура надворі"),
    ("Температура в городе", "Temperature in town", "Temperatur in der Stadt", "Температура в місті"),
    ("Запаса хватит примерно на столько часов", "This stock lasts about this many hours", "Der Vorrat reicht etwa so viele Stunden", "Запасу вистачить приблизно на стільки годин"),
    // --- управление ---
    ("Авто", "Auto", "Auto", "Авто"),
    ("Рабочие", "Workers", "Arbeiter", "Робітники"),
    ("Распределить рабочих автоматически", "Assign workers automatically", "Arbeiter automatisch zuteilen", "Розподілити робітників автоматично"),
    ("Развитие", "Development", "Ausbau", "Розвиток"),
    ("Законы", "Laws", "Gesetze", "Закони"),
    ("Сверхурочные", "Overtime", "Überstunden", "Надурочні"),
    ("+25% выработки, больше болезней", "+25% output, more illness", "+25% Leistung, mehr Krankheiten", "+25% виробітку, більше хвороб"),
    ("Жидкая похлёбка", "Thin soup", "Dünne Suppe", "Рідка юшка"),
    ("Еды на 40% меньше уходит, падает настроение", "40% less food used, morale drops", "40% weniger Essensverbrauch, schlechtere Stimmung", "Їжі на 40% менше, падає настрій"),
    ("+4°C и новые участки на уровнях 1, 3, 5", "+4°C and new plots at levels 1, 3, 5", "+4°C und neue Grundstücke auf Stufe 1, 3, 5", "+4°C і нові ділянки на рівнях 1, 3, 5"),
    ("Диспетчерская раздаёт работу сама.", "The dispatch center hands out the work on its own.", "Die Leitstelle teilt die Arbeit selbst zu.", "Диспетчерська роздає роботу сама."),
    ("утеплите город", "insulate the town", "Stadt isolieren", "утепліть місто"),
    ("Свободный участок", "Free plot", "Freies Grundstück", "Вільна ділянка"),
    ("Shift — по 5", "Shift — by 5", "Shift — in 5er-Schritten", "Shift — по 5"),
    // --- постройки (короткие и полные имена) ---
    ("Шахта", "Mine", "Zeche", "Шахта"),
    ("Лесопилка", "Sawmill", "Sägewerk", "Лісопилка"),
    ("Охотники", "Hunters", "Jäger", "Мисливці"),
    ("Теплица", "Greenhouse", "Gewächshaus", "Теплиця"),
    ("Мастерская", "Workshop", "Werkstatt", "Майстерня"),
    ("Медпункт", "Infirmary", "Sanitätsstelle", "Медпункт"),
    ("Часовня", "Chapel", "Kapelle", "Каплиця"),
    ("Угольная шахта", "Coal mine", "Kohlezeche", "Вугільна шахта"),
    ("уголь для генератора", "coal for the generator", "Kohle für den Generator", "вугілля для генератора"),
    ("дерево на постройки", "wood for building", "Holz für Bauten", "дерево для будівництва"),
    ("еда (в бурю добыча падает)", "food (hunting drops in storms)", "Essen (bei Sturm weniger Beute)", "їжа (у бурю видобуток падає)"),
    ("еда, но жжёт уголь и нужен тёплый город", "food, burns coal and needs a warm town", "Essen, verbraucht Kohle und braucht eine warme Stadt", "їжа, палить вугілля і потрібне тепле місто"),
    ("сталь из угля", "steel from coal", "Stahl aus Kohle", "сталь з вугілля"),
    ("лечит больных", "treats the sick", "heilt Kranke", "лікує хворих"),
    ("Склад", "Storage", "Lager", "Склад"),
    ("Амбар", "Granary", "Getreidespeicher", "Комора"),
    ("Добываемое теперь где-то помещается", "There is room now for what we bring in", "Was wir hereinbringen, hat jetzt Platz", "Здобуте тепер має де розміститись"),
    ("Зерно под замком: налёт унесёт меньше", "Grain under lock: a raid carries off less", "Korn unter Schloss: ein Angriff trägt weniger weg", "Зерно під замком: наліт забере менше"),
    // --- ресурсы, тепло, улучшения ---
    ("Уголь", "Coal", "Kohle", "Вугілля"),
    ("Дерево", "Wood", "Holz", "Дерево"),
    ("Еда", "Food", "Essen", "Їжа"),
    ("Сталь", "Steel", "Stahl", "Сталь"),
    ("уголь", "coal", "Kohle", "вугілля"),
    ("дерево", "wood", "Holz", "дерево"),
    ("еда", "food", "Essen", "їжа"),
    ("сталь", "steel", "Stahl", "сталь"),
    ("Выключен", "Off", "Aus", "Вимкнено"),
    ("Обычный", "Normal", "Normal", "Звичайний"),
    ("Усиленный", "Boosted", "Verstärkt", "Підсилений"),
    ("Перегрузка", "Overdrive", "Überlast", "Перевантаження"),
    ("Паровые буры: шахты +30% угля", "Steam drills: mines +30% coal", "Dampfbohrer: Zechen +30% Kohle", "Парові бури: шахти +30% вугілля"),
    ("Диспетчерская: рабочие распределяются сами", "Dispatcher: workers assign themselves", "Leitstelle: Arbeiter teilen sich selbst ein", "Диспетчерська: робітники розподіляються самі"),
    ("Тёплая одежда: на 40% меньше болезней от холода", "Warm clothes: 40% fewer cold illnesses", "Warme Kleidung: 40% weniger Erkältungen", "Теплий одяг: на 40% менше хвороб від холоду"),
    // --- житель ---
    ("Младенец", "Baby", "Säugling", "Немовля"),
    ("Малыш", "Toddler", "Kleinkind", "Малюк"),
    ("Ребёнок", "Child", "Kind", "Дитина"),
    ("Отрок", "Youth", "Jugendlicher", "Підліток"),
    ("Взрослый", "Adult", "Erwachsener", "Дорослий"),
    ("Старик", "Elder", "Greis", "Старий"),
    ("Рубить", "Chop", "Fällen", "Рубати"),
    ("Копать", "Dig", "Graben", "Копати"),
    ("Разведка", "Scouts", "Spähtrupp", "Розвідка"),
    ("Отпустить", "Release", "Freigeben", "Відпустити"),
    ("Специальность:", "Specialty:", "Spezialität:", "Спеціальність:"),
    ("ещё не выбрал", "undecided yet", "noch unentschieden", "ще не обрав"),
    ("Мастерство", "Skill", "Können", "Майстерність"),
    ("Здоровье", "Health", "Gesundheit", "Здоров'я"),
    ("болен", "ill", "krank", "хворий"),
    ("здоров", "healthy", "gesund", "здоровий"),
    ("ждет приказа", "awaiting orders", "wartet auf Befehle", "чекає наказу"),
    ("рубит дерево", "chopping wood", "fällt Holz", "рубає дерево"),
    ("копает руду", "digging ore", "gräbt Erz", "копає руду"),
    ("в разведке", "scouting", "auf Spähtrupp", "у розвідці"),
    ("Специальность житель выбирает сам. Клик по жителю — выбрать, X/C/V/B — приказ.", "Residents pick their own specialty. Click a resident to select, X/C/V/B to order.", "Bewohner wählen ihre Spezialität selbst. Klick auf einen Bewohner wählt aus, X/C/V/B gibt Befehle.", "Спеціальність житель обирає сам. Клік по жителю — вибрати, X/C/V/B — наказ."),
    ("Шахтёр", "Miner", "Bergmann", "Шахтар"),
    ("Лесоруб", "Lumberjack", "Holzfäller", "Лісоруб"),
    ("Охотник", "Hunter", "Jäger", "Мисливець"),
    ("Лекарь", "Healer", "Heiler", "Лікар"),
    ("Разведчик", "Scout", "Späher", "Розвідник"),
    ("Оборонщик", "Defender", "Verteidiger", "Оборонець"),
    // --- сход ---
    ("Топить генератор в полную силу", "Run the generator at full power", "Generator auf Volllast laufen lassen", "Топити генератор на повну силу"),
    ("Не пускать детей на мороз", "Keep children out of the frost", "Kinder nicht in die Kälte lassen", "Не пускати дітей на мороз"),
    ("Ставить часовню", "Build a chapel", "Eine Kapelle bauen", "Ставити каплицю"),
    ("народ собирается на площадь", "people gather at the square", "das Volk versammelt sich am Platz", "народ збирається на площу"),
    // --- разведка и карта ---
    ("Карта · M", "Map · M", "Karte · M", "Карта · M"),
    ("Карта земель", "Map of the lands", "Karte der Lande", "Карта земель"),
    ("Закрыть · Esc", "Close · Esc", "Schließen · Esc", "Закрити · Esc"),
    ("Город", "Town", "Stadt", "Місто"),
    ("Отряд в пути…", "The party is on the road…", "Der Trupp ist unterwegs…", "Загін у дорозі…"),
    ("ищут новые места", "searching for new places", "suchen neue Orte", "шукають нові місця"),
    ("Здесь ещё не ступала нога разведчика — отправьте разведку за кромку леса.", "No scout has set foot here yet — send scouts beyond the forest edge.", "Hier war noch kein Späher — schicke Späher über den Waldrand hinaus.", "Тут ще не ступала нога розвідника — надішліть розвідку за край лісу."),
    ("Клик по открытому месту — экспедиция. Неизвестные места серые, со знаком вопроса.", "Click a discovered place to send an expedition. Unknown places are grey with a question mark.", "Klick auf einen entdeckten Ort startet eine Expedition. Unbekannte Orte sind grau mit Fragezeichen.", "Клік по відкритому місцю — експедиція. Невідомі місця сірі, зі знаком питання."),
    ("км", "km", "km", "км"),
    ("даёт надежду", "brings hope", "bringt Hoffnung", "дає надію"),
    ("не хватает", "not enough", "nicht genug", "не вистачає"),
    ("нет места", "no room", "kein Platz", "немає місця"),
    ("достроено", "built out", "ausgebaut", "достбудовано"),
    ("БУРЯ · ещё {0} ч", "STORM · {0} h left", "STURM · noch {0} h", "БУРЯ · ще {0} год"),
    ("Буря через {0} ч", "Storm in {0} h", "Sturm in {0} h", "Буря через {0} год"),
    ("Участок закрыт: нужно утепление {0} ур.", "Plot locked: insulation level {0} needed", "Feld gesperrt: Dämmstufe {0} nötig", "Ділянка зачинена: потрібне утеплення {0} р."),
    ("Часовня ×{0}: даёт надежду", "Chapel ×{0}: brings hope", "Kapelle ×{0}: bringt Hoffnung", "Часовня ×{0}: дає надію"),
    ("Дней", "Days", "Tage", "Днів"),
    ("свободно", "free", "frei", "вільні"),
    ("Рабочих {0}/{1}", "Workers {0}/{1}", "Arbeiter {0}/{1}", "Робітників {0}/{1}"),
    ("{0}: +{1}°C, {2} угля/ч", "{0}: +{1}°C, {2} coal/h", "{0}: +{1}°C, {2} Kohle/Std.", "{0}: +{1}°C, {2} вугілля/год"),
    ("Развести огонь · {0} дер.", "Light the fire · {0} wood", "Feuer machen · {0} Holz", "Розвести вогонь · {0} дер."),
    ("Нужно {0} дерева", "Needs {0} wood", "Braucht {0} Holz", "Потрібно {0} дерева"),
    ("Утепление {0}/8", "Insulation {0}/8", "Dämmung {0}/8", "Утеплення {0}/8"),
    ("Буря позади", "The storm is behind you", "Der Sturm liegt hinter euch", "Буря позаду"),
    ("Выжили {0} человек", "{0} people survived", "{0} Menschen haben überlebt", "{0} людей вижили"),
    ("Условные знаки", "Legend", "Legende", "Умовні знаки"),
    ("Опасность", "Danger", "Gefahr", "Небезпека"),
    ("{0} из {1} мест", "{0} of {1} places", "{0} von {1} Orten", "{0} з {1} місць"),
    ("Разведка ищет новые места", "The scouts are looking for new places", "Die Späher suchen neue Orte", "Розвідка шукає нові місця"),
    ("пройдено {0}% пути", "{0}% of the road covered", "{0}% des Weges geschafft", "пройдено {0}% шляху"),
    ("в пути ещё {0} ч", "{0} h still on the road", "noch {0} h unterwegs", "у дорозі ще {0} год"),
    ("Буря за кромкой леса", "A storm rages beyond the forest edge", "Ein Sturm tobt über dem Waldrand", "Буря за краєм лісу"),
    ("Неизвестное место", "Unknown place", "Unbekannter Ort", "Невідоме місце"),
    ("Отправьте разведку за кромку леса.", "Send scouts beyond the forest edge.", "Schicke Späher über den Waldrand hinaus.", "Надішліть розвідку за край лісу."),
    ("Клик — отправить отряд", "Click to send the party", "Klick schickt den Trupp los", "Клік — надіслати загін"),
    ("отряд уже в пути", "the party is already on the road", "der Trupp ist schon unterwegs", "загін уже в дорозі"),
    ("Озеро", "Lake", "See", "Озеро"),
    ("Рудник", "Mine", "Erzgrube", "Рудник"),
    ("Рыбное место", "Fishing spot", "Fischgrund", "Рибне місце"),
    ("Стан", "Camp", "Lager", "Стан"),
    ("Бор", "Pine wood", "Kiefernwald", "Бір"),
    ("Пещера", "Cave", "Höhle", "Печера"),
    ("Подземелье", "Dungeon", "Verlies", "Підземелля"),
    ("спокойно", "calm", "ruhig", "спокійно"),
    ("опасно", "dangerous", "gefährlich", "небезпечно"),
    ("смертельно", "deadly", "tödlich", "смертельно"),
    ("Тихое озеро", "Quiet Lake", "Stiller See", "Тихе озеро"),
    ("Кривой рудник", "Crooked Mine", "Krumme Grube", "Кривий рудник"),
    ("Рыбачья заводь", "Fisher's Backwater", "Fischerbucht", "Рибальська заводь"),
    ("Старый стан", "Old Camp", "Altes Lager", "Старий стан"),
    ("Еловый бор", "Spruce Wood", "Fichtenwald", "Ялиновий бір"),
    ("Мшистая пещера", "Mossy Cave", "Moosige Höhle", "Мохната печера"),
    ("Студёный ключ", "Cold Spring", "Kalte Quelle", "Студене джерело"),
    ("Заброшенная шахта", "Abandoned Shaft", "Verlassener Schacht", "Закинута шахта"),
    ("Бобровая запруда", "Beaver Dam", "Biberdamm", "Боброва гребля"),
    ("Пепелище", "Ashen Site", "Brandstätte", "Попелище"),
    ("Горелый лес", "Burnt Forest", "Verbrannter Wald", "Горілий ліс"),
    ("Ледяной грот", "Ice Grotto", "Eisgrotte", "Крижаний грот"),
    ("Зеркальное озеро", "Mirror Lake", "Spiegelsee", "Дзеркальне озеро"),
    ("Глубокий рудник", "Deep Mine", "Tiefe Grube", "Глибокий рудник"),
    ("Тихая заводь", "Quiet Backwater", "Stille Bucht", "Тиха заводь"),
    ("Охотничья стоянка", "Hunters' Camp", "Jägerlager", "Мисливський табір"),
    ("Вековой бор", "Ancient Pine Wood", "Uralter Kiefernwald", "Віковий бір"),
    ("Сырая пещера", "Damp Cave", "Feuchte Höhle", "Сира печера"),
    ("Тёмное озеро", "Dark Lake", "Dunkler See", "Темне озеро"),
    ("Ржавый рудник", "Rusty Mine", "Rostige Grube", "Іржавий рудник"),
    ("Затопленный склеп", "Flooded Crypt", "Überflutete Gruft", "Затоплений склеп"),
    ("Каменный лабиринт", "Stone Labyrinth", "Steinlabyrinth", "Кам'яний лабіринт"),
    ("Ледяная крепость", "Ice Fortress", "Eisfestung", "Крижана фортеця"),
    ("Провал", "The Abyss", "Der Abgrund", "Провалля"),
    // --- раздел «База» ---
    ("Уровни построек", "Building levels", "Gebäudestufen", "Рівні будівель"),
    // --- катсцены ---
    ("Пропустить · Esc", "Skip · Esc", "Überspringen · Esc", "Пропустити · Esc"),
    ("Esc — продолжить игру", "Esc — continue the game", "Esc — Spiel fortsetzen", "Esc — продовжити гру"),
    ("Огонь разожжён", "Fire is lit", "Feuer entfacht", "Вогонь розведено"),
    ("Генератор гудит. В город вернулось тепло.", "The generator hums. Warmth returns to the town.", "Der Generator brummt. Wärme kehrt in die Stadt zurück.", "Генератор гуде. У місто повернулося тепло."),
    ("Построено: ", "Built: ", "Gebaut: ", "Збудовано: "),
    ("Улучшение: ", "Upgrade: ", "Verbesserung: ", "Покращення: "),
    ("Утепление: уровень ", "Insulation: level ", "Isolierung: Stufe ", "Утеплення: рівень "),
    ("Город теплее, открыты новые участки.", "The town is warmer, new plots are open.", "Die Stadt ist wärmer, neue Grundstücke sind offen.", "Місто тепліше, відкрито нові ділянки."),
    ("Люди чуть увереннее смотрят вперёд", "People look ahead with a little more confidence", "Die Menschen blicken etwas zuversichtlicher", "Люди трохи впевненіше дивляться вперед"),
    // --- обучение ---
    ("Добро пожаловать во Frostbound", "Welcome to Frostbound", "Willkommen in Frostbound", "Ласкаво просимо до Frostbound"),
    ("Мир замёрз, а ваш город держится на одном генераторе. Нужно продержаться 60 дней и пережить пять бурь. Покажу основы за минуту. Игра пока на паузе.", "The world has frozen and your town rests on a single generator. Hold out for 60 days and survive five storms. I will show you the basics in a minute. The game is paused for now.", "Die Welt ist erfroren und deine Stadt hängt an einem einzigen Generator. Halte 60 Tage durch und überstehe fünf Stürme. Ich zeige dir in einer Minute die Grundlagen. Das Spiel ist vorerst pausiert.", "Світ замерз, а ваше місто тримається на одному генераторі. Треба протриматися 60 днів і пережити п'ять бур. Покажу основи за хвилину. Гра поки на паузі."),
    ("Разожгите огонь", "Light the fire", "Entfache das Feuer", "Розпаліть вогонь"),
    ("Генератор холоден. Нажмите «Развести огонь» слева — это стоит дерева. Пока огня нет, в городе мороз.", "The generator is cold. Press \"Light the fire\" on the left — it costs wood. Until there is fire, the town freezes.", "Der Generator ist kalt. Drücke links auf \"Feuer entfachen\" — das kostet Holz. Ohne Feuer friert die Stadt.", "Генератор холодний. Натисніть «Розпалити вогонь» ліворуч — це коштує дерева. Поки вогню немає, у місті мороз."),
    ("Тепло и запасы", "Warmth and stocks", "Wärme und Vorräte", "Тепло і запаси"),
    ("Сверху: день, температура снаружи и в городе, запасы угля, дерева, еды и стали. Когда уголь или еда подходят к концу, рядом появляются часы, на которые их хватит.", "On top: the day, outdoor and indoor temperature, stocks of coal, wood, food and steel. When coal or food runs low, the hours left appear next to it.", "Oben: Tag, Temperatur draußen und in der Stadt, Vorräte an Kohle, Holz, Essen und Stahl. Wenn Kohle oder Essen zur Neige gehen, erscheinen daneben die verbleibenden Stunden.", "Вгорі: день, температура надворі й у місті, запаси вугілля, дерева, їжі та сталі. Коли вугілля чи їжа добігають кінця, поруч з'являються години, на які їх вистачить."),
    ("Слева выбирается режим генератора. Чем он сильнее, тем теплее и тем больше уходит угля. Перед бурей повышайте режим заранее.", "On the left you pick the generator mode. The stronger it is, the warmer it is — and the more coal it burns. Raise the mode before a storm.", "Links wählst du den Generatorbetrieb. Je stärker er ist, desto wärmer — und desto mehr Kohle verbraucht er. Erhöhe den Betrieb rechtzeitig vor einem Sturm.", "Ліворуч обирається режим генератора. Чим він сильніший, тим тепліше і тим більше йде вугілля. Перед бурею підвищуйте режим заздалегідь."),
    ("Постройте здание", "Build a structure", "Errichte ein Gebäude", "Збудуйте будівлю"),
    ("Выберите здание внизу, например «Шахта» (клавиша Q). Шахта даёт уголь для генератора.", "Pick a building at the bottom, for example \"Mine\" (key Q). The mine gives coal for the generator.", "Wähle unten ein Gebäude, zum Beispiel \"Zeche\" (Taste Q). Die Zeche liefert Kohle für den Generator.", "Виберіть будівлю внизу, наприклад «Шахта» (клавіша Q). Шахта дає вугілля для генератора."),
    ("Выберите участок", "Pick a plot", "Wähle ein Grundstück", "Виберіть ділянку"),
    ("Теперь кликните по светящемуся кругу рядом с генератором. Правая кнопка мыши отменяет выбор.", "Now click a glowing circle near the generator. The right mouse button cancels the choice.", "Klicke nun auf einen leuchtenden Kreis beim Generator. Die rechte Maustaste bricht die Auswahl ab.", "Тепер клікніть по сяючому колу біля генератора. Права кнопка миші скасовує вибір."),
    ("Здание работает только с людьми. Нажмите «Авто» в окне «Управление» (клавиша Tab): рабочие распределятся сами.", "A building only works with people. Press \"Auto\" in the \"Control\" panel (key Tab): the workers will be assigned by themselves.", "Ein Gebäude arbeitet nur mit Leuten. Drücke \"Auto\" im Fenster \"Verwaltung\" (Taste Tab): die Arbeiter werden von selbst zugeteilt.", "Будівля працює лише з людьми. Натисніть «Авто» у вікні «Керування» (клавіша Tab): робітники розподіляться самі."),
    ("В «Управлении» есть утепление: оно греет город и открывает новые участки. Копите дерево и сталь. Там же улучшения и законы.", "In \"Control\" there is insulation: it warms the town and opens new plots. Save up wood and steel. Upgrades and laws are there too.", "In \"Verwaltung\" gibt es Isolierung: sie wärmt die Stadt und öffnet neue Grundstücke. Spare Holz und Stahl. Dort findest du auch Verbesserungen und Gesetze.", "У «Керуванні» є утеплення: воно гріє місто й відкриває нові ділянки. Збирайте дерево і сталь. Там же покращення та закони."),
    ("Камера и скорость", "Camera and speed", "Kamera und Tempo", "Камера і швидкість"),
    ("Правая кнопка мыши — поворот, колесо — масштаб, стрелки — сдвиг. Пробел — пауза, 1/2/3 — скорость. Удачи!", "Right mouse — rotate, wheel — zoom, arrows — pan. Space — pause, 1/2/3 — speed. Good luck!", "Rechte Maustaste — drehen, Rad — zoomen, Pfeile — verschieben. Leertaste — Pause, 1/2/3 — Tempo. Viel Glück!", "Права кнопка миші — поворот, колесо — масштаб, стрілки — зсув. Пробел — пауза, 1/2/3 — швидкість. Успіхів!"),
    ("Выполните действие, чтобы продолжить…", "Complete the action to continue…", "Führe die Aktion aus, um fortzufahren…", "Виконайте дію, щоб продовжити…"),
    ("Далее", "Next", "Weiter", "Далі"),
    ("Пропустить обучение", "Skip tutorial", "Tutorial überspringen", "Пропустити навчання"),
    // --- короткие подписи и единицы ---
    ("День", "Day", "Tag", "День"),
    ("Людей", "People", "Leute", "Людей"),
    ("Снег", "Snow", "Schnee", "Сніг"),
    ("см", "cm", "cm", "см"),
    ("Участки", "Plots", "Grundstücke", "Ділянки"),
    ("д", "w", "H", "д"),
    ("с", "s", "S", "с"),
    ("Открыто мест", "Places found", "Gefundene Orte", "Відкрито місць"),
    ("Оружие мастерской", "Workshop weapons", "Werkstatt-Waffen", "Зброя майстерні"),
    ("Отряд в пути", "The party is on the road", "Der Trupp ist unterwegs", "Загін у дорозі"),
    ("ещё", "left:", "noch", "ще"),
    ("ч", "h", "Std.", "год"),
    ("ур.", "lvl", "St.", "рів."),
    ("Налёт: сила", "Raid: strength", "Überfall: Stärke", "Набіг: сила"),
    ("оружие мастерской", "workshop weapons", "Werkstatt-Waffen", "зброя майстерні"),
    ("Население", "Population", "Bevölkerung", "Населення"),
    ("больных", "sick", "kranke", "хворих"),
    ("погибло", "dead", "tot", "загинуло"),
    ("Горит", "Burning", "Verbrauch", "Горить"),
    ("угля/ч", "coal/h", "Kohle/Std.", "вугілля/год"),
    // --- склад и амбар ---
    ("дер.", "wood", "Holz", "дер."),
    ("ст.", "steel", "Stahl", "стал."),
    ("Стоимость: {0}", "Cost: {0}", "Kosten: {0}", "Вартість: {0}"),
    ("построено {0}/{1}", "built {0}/{1}", "gebaut {0}/{1}", "побудовано {0}/{1}"),
    ("{0}: склад держит до {1}, всё сверх — добыча впустую", "{0}: the store holds up to {1}, anything above is gathered in vain", "{0}: das Lager fasst bis zu {1}, darüber wird umsonst gefördert", "{0}: склад тримає до {1}, усе понад — даремне добування"),
    ("Склад полон: добыча уходит впустую", "Store full: gathering goes to waste", "Lager voll: Förderung verpufft", "Склад повний: видобуток даремний"),
    ("{0}: до {1} → до {2}", "{0}: up to {1} → up to {2}", "{0}: bis {1} → bis {2}", "{0}: до {1} → до {2}"),
    ("всё, что не влезет, рабочие добывают впустую", "whatever does not fit is gathered for nothing", "was nicht hineinpasst, wird umsonst gefördert", "усе, що не влізе, добувається даремно"),
    ("при прорыве налёт уносит {0}% еды, без амбара — {1}%", "a breach costs {0}% of food, without a granary {1}%", "ein Durchbruch kostet {0}% der Nahrung, ohne Speicher {1}%", "прорив забирає {0}% їжі, без комори — {1}%"),
    ("Склад ×{0}: предел запаса", "Storage ×{0}: stock limit", "Lager ×{0}: Vorratsgrenze", "Склад ×{0}: межа запасу"),
    ("Амбар ×{0}: при прорыве уходит {1}% еды, а не {2}%", "Granary ×{0}: a breach takes {1}% of food, not {2}%", "Speicher ×{0}: ein Durchbruch raubt {1}% statt {2}% der Nahrung", "Комора ×{0}: прорив забирає {1}% їжі, а не {2}%"),
    // --- окно настроек ---
    ("Настройки", "Settings", "Einstellungen", "Налаштування"),
    ("Игра", "Game", "Spiel", "Гра"),
    ("Звук", "Sound", "Ton", "Звук"),
    ("Экран", "Screen", "Bildschirm", "Екран"),
    ("Язык", "Language", "Sprache", "Мова"),
    ("Соцсети", "Social", "Soziales", "Мережі"),
    ("Закрыть", "Close", "Schließen", "Закрити"),
    ("F1 или Esc — закрыть", "F1 or Esc closes the window", "F1 oder Esc schließt das Fenster", "F1 або Esc закриває вікно"),
    ("Короткие наезды камеры", "Short camera push-ins", "Kurze Kamerafahrten", "Короткі наїзди камери"),
    ("Пара секунд на постройку, улучшение или открытие нового участка.", "A couple of seconds on a build, an upgrade or a new plot.", "Ein paar Sekunden bei Bau, Verbesserung oder neuem Grundstück.", "Кілька секунд на будівництво, покращення чи нову ділянку."),
    ("Пролог при новой игре", "Prologue on a new game", "Prolog bei neuem Spiel", "Пролог при новій грі"),
    ("Пять кадров о том, как город остался без тепла.", "Five shots about how the town lost its heat.", "Fünf Szenen darüber, wie die Stadt ohne Wärme blieb.", "П'ять кадрів про те, як місто лишилось без тепла."),
    ("Общая громкость", "Master volume", "Gesamtlautstärke", "Загальна гучність"),
    ("Музыка", "Music", "Musik", "Музика"),
    ("Эффекты", "Effects", "Effekte", "Ефекти"),
    ("Громкость применяется сразу, в том же кадре — перезапуск не нужен.", "Volume applies in the same frame — no restart needed.", "Die Lautstärke gilt sofort im selben Frame — kein Neustart nötig.", "Гучність застосовується одразу, у тому ж кадрі — перезапуск не потрібен."),
    ("Проверить звук", "Test sound", "Ton testen", "Перевірити звук"),
    ("Общая громкость на нуле — поднимите ползунок, иначе проверку не слышно.", "Master volume is at zero — raise the slider, otherwise the test is inaudible.", "Die Gesamtlautstärke steht auf Null — Regler anheben, sonst ist der Test nicht hörbar.", "Загальна гучність на нулі — підніміть повзунок, інакше перевірку не чути."),
    ("Слышны оба удара — вывод работает. Тишина чаще всего значит, что система направила звук на другое устройство: проверьте динамик в настройках ОС.", "If both beats are audible, the output works. Silence usually means the system routed audio to another device — check the speaker in your OS settings.", "Sind beide Schläge hörbar, funktioniert der Ausgang. Stille bedeutet meist, dass das System den Ton an ein anderes Gerät leitet — Lautsprecher in den Einstellungen des Betriebssystems prüfen.", "Чути обидва удари — вивід працює. Тиша найчастіше означає, що система направила звук на інший пристрій: перевірте динамік у налаштуваннях ОС."),
    ("Полный экран", "Fullscreen", "Vollbild", "Повний екран"),
    ("Без рамок и заголовка окна — игра занимает весь монитор.", "No window borders or title bar — the game fills the monitor.", "Ohne Rahmen und Titelleiste — das Spiel füllt den Monitor.", "Без рамок і заголовка вікна — гра займає весь монітор."),
    ("Вертикальная синхронизация", "Vertical sync", "Vertikale Synchronisation", "Вертикальна синхронізація"),
    ("Выключите, если не хватает кадров, — картинка может рваться.", "Turn it off if frames are missing — the image may tear.", "Ausschalten, wenn Bilder fehlen — das Bild kann reißen.", "Вимкніть, якщо не вистачає кадрів, — картинка може рватися."),
    ("Свечение огня", "Fire glow", "Feuerschein", "Сяйво вогню"),
    ("Интерфейс меняется сразу, выбор сохраняется между запусками.", "The interface changes at once and the choice survives restarts.", "Die Oberfläche wechselt sofort, die Wahl bleibt nach dem Neustart.", "Інтерфейс змінюється одразу, вибір зберігається між запусками."),
    ("Открыть", "Open", "Öffnen", "Відкрити"),
    ("Копировать", "Copy", "Kopieren", "Копіювати"),
    ("Ссылка скопирована", "Link copied", "Link kopiert", "Посилання скопійовано"),
    ("Ссылки заданы в игре и ведут на страницы проекта.", "The links are set in the game and lead to the project pages.", "Die Links sind im Spiel hinterlegt und führen zu den Projektseiten.", "Посилання задані в грі та ведуть на сторінки проєкту."),
    // --- вкладка «Соцсети»: названия и пояснения ссылок ---
    ("Релизы", "Releases", "Releases", "Релізи"),
    ("готовый .exe для Windows и сборка для Linux", "ready .exe for Windows and a build for Linux", "fertige .exe für Windows und ein Build für Linux", "готовий .exe для Windows і збірка для Linux"),
    ("исходники, лицензия MIT, история изменений", "source, MIT license, changelog", "Quellcode, MIT-Lizenz, Änderungshistorie", "вихідний код, ліцензія MIT, історія змін"),
    ("Тре́йлер", "Trailer", "Trailer", "Трейлер"),
    ("45 секунд живой игры", "45 seconds of live gameplay", "45 Sekunden lebendes Gameplay", "45 секунд живої гри"),
    ("Сообщить об ошибке", "Report a bug", "Fehler melden", "Повідомити про помилку"),
    ("завести issue на GitHub", "open a GitHub issue", "ein GitHub-Issue anlegen", "завести issue на GitHub"),
    ("страница игры и новости", "game page and news", "Spielseite und Neuigkeiten", "сторінка гри та новини"),
    // Сетевая панель: строки добавились вместе с коопом на четверых, а строк в таблице не было,
    // поэтому в EN/DE/UK панель показывала русский.
    ("Игра по сети: до четырёх", "Network play: up to four", "Netzwerkspiel: bis zu vier", "Гра мережею: до чотирьох"),
    ("Хост", "Host", "Host", "Хост"),
    ("Игрок", "Player", "Spieler", "Гравець"),
    ("в игре", "in the game", "im Spiel", "у грі"),
    ("это вы", "that's you", "das bist du", "це ви"),
    ("Игроков в этом городе", "Players in this town", "Spieler in dieser Stadt", "Гравців у цьому місті"),
    ("Назовите этот адрес друзьям. Вы в одной сети Wi-Fi или LAN.", "Give this address to your friends. You need to be on the same Wi-Fi or LAN.", "Gebt diese Adresse euren Freunden. Ihr müsst im selben WLAN oder LAN sein.", "Назвіть цю адресу друзям. Ви маєте бути в одній мережі Wi-Fi або LAN."),
    ("Склад держит до {0}", "Storage holds up to {0}", "Lager fasst bis zu {0}", "Склад тримає до {0}"),
    // Строки, которые были в интерфейсе, но в таблицу не попадали: их видно было только в EN/DE/UK.
    ("/ч", "/h", "/h", "/год"),
    ("Frostbound — последний генератор", "Frostbound — the last generator", "Frostbound — der letzte Generator", "Frostbound — останній генератор"),
    ("Сход · {0}", "Assembly · {0}", "Versammlung · {0}", "Схід · {0}"),
    ("за {0}", "for {0}", "dafür {0}", "за {0}"),
    ("против {0}", "against {0}", "dagegen {0}", "проти {0}"),
    ("защита {0}", "defense {0}", "Verteidigung {0}", "захист {0}"),
    ("Ур. {0}: +10% к выработке · {1}", "Lv. {0}: +10% output · {1}", "Stufe {0}: +10 % Ertrag · {1}", "Рів. {0}: +10 % до виробітку · {1}"),
    ("Ограждение вокруг города: +{0} к защите за каждое укрепление при уровне стены {1} из 5. Ближайший налёт: сила {2} против защиты {3}.", "Enclosure around the town: +{0} defense per fortification at wall level {1} of 5. Next raid: strength {2} against defense {3}.", "Umauerung um die Stadt: +{0} Verteidigung pro Befestigung bei Mauerstufe {1} von 5. Nächster Angriff: Stärke {2} gegen Verteidigung {3}.", "Огорожа навколо міста: +{0} до захисту за кожне укріплення при рівні стіни {1} з 5. Найближчий наліт: сила {2} проти захисту {3}."),
    ("Улучшить стену · {0} (ур. {1}/5)", "Upgrade wall · {0} (lvl {1}/5)", "Mauer verbessern · {0} (Stufe {1}/5)", "Покращити стіну · {0} (рів. {1}/5)"),
    ("Уровень стены: частокол, укреплённый частокол, каменная стена, башни, ворота. С уровнем каждое укрепление защищает сильнее.", "Wall level: palisade, reinforced palisade, stone wall, towers, gates. Each level makes every fortification defend stronger.", "Mauerstufe: Palisade, verstärkte Palisade, Steinmauer, Türme, Tore. Jede Stufe schützt jede Befestigung stärker.", "Рівень стіни: частокол, укріплений частокол, кам'яна стіна, вежі, ворота. З рівнем кожне укріплення захищає сильніше."),
    ("Стена улучшена до уровня {0}: каждое укрепление даёт {1} защиты.", "Wall upgraded to level {0}: every fortification gives {1} defense.", "Mauer auf Stufe {0} verbessert: jede Befestigung gibt {1} Verteidigung.", "Стіну покращено до рівня {0}: кожне укріплення дає {1} захисту."),
    ("Укрепить · {0} ({1}/16)", "Fortify · {0} ({1}/16)", "Befestigen · {0} ({1}/16)", "Укріпити · {0} ({1}/16)"),
    ("идут в «{0}»", "heading to “{0}”", "nach „{0}“", "курс на «{0}»"),
    ("Разведать неизвестное · {0} еды", "Scout the unknown · {0} food", "Unbekanntes erkunden · {0} Nahrung", "Розвідати невідоме · {0} їжі"),
    ("в брандмауэре Windows (порт {0}).", "in the Windows firewall (port {0}).", "in der Windows-Firewall (Port {0}).", "у брандмауері Windows (порт {0})."),
    // Хроника. Шаблон хранится в русском виде (см. sim::LogLine), поэтому перевод нужен и ему,
    // и всем подстановкам, которые приходят именами: иначе в коопе клиент читает журнал хоста.
    ("Генератор холодный, огонь не разведён. Люди ждут в темноте.", "The generator is cold, no fire is lit. People wait in the dark.", "Der Generator ist kalt, kein Feuer angezündet. Die Leute warten in der Dunkelheit.", "Генератор холодний, вогонь не розведено. Люди чекають у темряві."),
    ("Разведите огонь и добудьте уголь, пока мороз не забрал своё.", "Light the fire and dig coal before the frost takes its toll.", "Zündet das Feuer an und fördert Kohle, bevor der Frost seinen Zoll fordert.", "Розведіть вогонь і добувайте вугілля, доки мороз не забрав своє."),
    ("Разведчики ушли за кромку леса искать новые места.", "The scouts went past the treeline to look for new places.", "Die Späher zogen über die Waldgrenze und suchen neue Stellen.", "Розвідчики пішли за кромку лісу шукати нові місця."),
    ("В подземелье нужен отряд с оружием: его куёт мастерская.", "The dungeon needs an armed party: the workshop forges the weapons.", "Für die Gruft braucht man eine bewaffnete Gruppe: die Werkstatt schmiedet die Waffen.", "У підземеллі потрібен загін зі зброєю: її кує майстерня."),
    ("Отряд ушёл к месту «{0}».", "The party left for “{0}”.", "Die Gruppe zog nach „{0}“ los.", "Загін пішов до місця «{0}»."),
    ("Разведка донесла: {0} «{1}» — {2}.", "Scouts report: {0} “{1}” — {2}.", "Der Spähtrupp meldet: {0} „{1}“ — {2}.", "Розвідка передала: {0} «{1}» — {2}."),
    ("Разведчики обошли всё вокруг: новых мест не осталось.", "The scouts covered everything around: no new places are left.", "Die Späher haben die ganze Umgebung abgesucht: keine neuen Stellen mehr.", "Розвідчики обійшли все довкола: нових місць не лишилось."),
    ("Экспедиция к месту «{0}» вернулась: +{1} угля, +{2} дерева, +{3} еды, +{4} стали.{5}", "The trip to “{0}” came back: +{1} coal, +{2} wood, +{3} food, +{4} steel.{5}", "Die Expedition nach „{0}“ ist zurück: +{1} Kohle, +{2} Holz, +{3} Nahrung, +{4} Stahl.{5}", "Експедиція до місця «{0}» повернулася: +{1} вугілля, +{2} деревини, +{3} їжі, +{4} сталі.{5}"),
    (" Часть добычи не влезла — пришлось оставить на месте.", " Part of the haul did not fit and was left behind.", " Ein Teil der Beute passte nicht hinein und blieb liegen.", " Частину здобичі не вмістилось — лишили на місці."),
    ("Экспедиция к месту «{0}» потеряла человека.", "The trip to “{0}” lost a person.", "Die Expedition nach „{0}“ hat einen Menschen verloren.", "Експедиція до місця «{0}» втратила людину."),
    ("Склад №{0}: теперь можно держать {1} угля, {2} дерева, {3} еды и {4} стали.", "Storage #{0}: now you can keep {1} coal, {2} wood, {3} food and {4} steel.", "Lager #{0}: jetzt passen {1} Kohle, {2} Holz, {3} Nahrung und {4} Stahl hinein.", "Склад №{0}: тепер можна тримати {1} вугілля, {2} деревини, {3} їжі та {4} сталі."),
    ("Амбар №{0}: при прорыве налёт унесёт {1}% еды вместо {2}%.", "Barn #{0}: if they break through, the raid takes {1}% of the food instead of {2}%.", "Scheune #{0}: Beim Durchbruch trägt der Angriff {1} % der Nahrung davon statt {2} %.", "Амбар №{0}: при прориві наліт унесе {1}% їжі замість {2}%."),
    ("Построена часовня: люди чуть увереннее смотрят вперёд.", "A chapel is standing: people look ahead a little more surely.", "Die Kapelle ist gebaut: Die Menschen blicken etwas zuversichtlicher nach vorn.", "Побудовано каплицю: люди дещо впевненіше дивляться вперед."),
    ("Огонь разожжён: генератор гудит, в город вернулось тепло.", "The fire is lit: the generator hums and warmth came back to town.", "Das Feuer ist entzündet: Der Generator brummt, Wärme kehrte in die Stadt zurück.", "Вогонь розведено: генератор гуде, у місто повернулось тепло."),
    ("{0}: уровень {1} — работа быстрее, здание краше.", "{0}: level {1} — work runs faster, the building looks better.", "{0}: Stufe {1} — die Arbeit läuft schneller, das Gebäude ist schöner.", "{0}: рівень {1} — робота швидша, будівля гарніша."),
    ("Построено укрепление: защита города {0} из 16.", "A fortification is built: town defense {0} of 16.", "Befestigung gebaut: Stadtverteidigung {0} von 16.", "Побудовано укріплення: захист міста {0} з 16."),
    ("Костёр горит: слот {0} из {1}; лагеря: {2} — цепочки костров греют город и открывают новые кольца участков.", "A campfire is burning: slot {0} of {1}; camps: {2} — chains of fires warm the town and open new rings of plots.", "Ein Feuer brennt: Platz {0} von {1}; Lager: {2} — Feuerketten wärmen die Stadt und öffnen neue Bauplätze-Ringe.", "Багаття горить: слот {0} з {1}; табори: {2} — ланцюги багаттів гріють місто й відкривають нові кільця ділянок."),
    ("Костёр · {0} ({1}/{2})", "Campfire · {0} ({1}/{2})", "Feuer · {0} ({1}/{2})", "Багаття · {0} ({1}/{2})"),
    ("Костёр в кольце вокруг генератора. Соседние костры стакаются: цепочка из трёх костров даёт лагерь и открывает новое кольцо городских участков. Тепло: +{0}°C за костёр в цепочке (не больше четырёх).", "A campfire in the ring around the generator. Neighbouring fires stack: a chain of three becomes a camp and opens a new ring of town plots. Warmth: +{0}°C per fire in the chain (four at most).", "Ein Feuer im Ring um den Generator. Benachbarte Feuer stapeln sich: eine Kette aus drei wird ein Lager und öffnet einen neuen Ring Bauplätze. Wärme: +{0} °C pro Feuer in der Kette (höchstens vier).", "Багаття в колі навколо генератора. Сусідні багаття стакаються: ланцюг із трьох дає табір і відкриває нове кільце міських ділянок. Тепло: +{0}°C за багаття в ланцюгу (не більше чотирьох)."),
    ("Налёт отбит: защита {0} против {1}.", "Raid repelled: defense {0} against {1}.", "Angriff abgewehrt: Verteidigung {0} gegen {1}.", "Наліт відбито: захист {0} проти {1}."),
    ("Налёт прорвался ({0} против {1}): погибло {2}, унесено {3} еды.", "The raid broke through ({0} against {1}): {2} died, {3} food was taken.", "Der Angriff ist durchgebrochen ({0} gegen {1}): {2} Tote, {3} Nahrung geraubt.", "Наліт прорвався ({0} проти {1}): загинуло {2}, винесено {3} їжі."),
    ("Началась буря! Топите сильнее и берегите людей.", "The storm begins! Stoke harder and protect the people.", "Der Sturm beginnt! Heizen Sie stärker und schützen Sie die Leute.", "Почалась буря! Топіть сильніше і бережіть людей."),
    ("Буря утихла.", "The storm has passed.", "Der Sturm hat sich gelegt.", "Буря вщухла."),
    ("За сутки умерло: {0}.", "Died in a day: {0}.", "Tote pro Tag: {0}.", "За добу померло: {0}."),
    ("К городу вышли выжившие: +{0}.", "Survivors reached the town: +{0}.", "Überlebende erreichen die Stadt: +{0}.", "До міста вийшли вцілілі: +{0}."),
    ("Сход: {0} за, {1} против. Решили — {2}", "Assembly: {0} for, {1} against. Decided — {2}", "Versammlung: {0} dafür, {1} dagegen. Beschlossen — {2}", "Схід: {0} за, {1} проти. Вирішили — {2}"),
    ("Сход: {0} за, {1} против. Отвергли «{2}», народ ропщет", "Assembly: {0} for, {1} against. Rejected “{2}”, the town grumbles", "Versammlung: {0} dafür, {1} dagegen. „{2}“ abgelehnt, die Leute murren", "Схід: {0} за, {1} проти. Відхилили «{2}», народ ропоче"),
    ("Народ идёт на площадь: {0}", "People come to the square: {0}", "Die Leute kommen auf den Platz: {0}", "Народ іде на площу: {0}"),
    ("Срублено дерево: +{0} дерева", "Tree felled: +{0} wood", "Baum gefällt: +{0} Holz", "Зрубано дерево: +{0} деревини"),
    ("Жила выбита подчистую", "The vein is worked out", "Die Ader ist leer abgebaut", "Жилу вибито дочиста"),
    ("Разведка принесла еду: +{0}", "The scouts brought food: +{0}", "Die Späher brachten Nahrung: +{0}", "Розвідка принесла їжу: +{0}"),
    // Итог партии: хост пересылает причину по-русски, поэтому переводится она на экране, а не при смерти города.
    ("Город вымер.", "The town died out.", "Die Stadt ist ausgestorben.", "Місто вимерло."),
    ("Вас свергли: недовольство дошло до предела.", "You were overthrown: discontent reached its limit.", "Ihr wurden gestürzt: die Unzufriedenheit ist übergekocht.", "Вас скинули: невдоволення дійшло межі."),
    ("Надежда угасла: люди ушли в метель.", "Hope went out: the people walked into the snowstorm.", "Die Hoffnung erlosch: Die Menschen gingen in den Schneesturm.", "Надія згасла: люди пішли у заметіль."),
    // Сетевой статус: его пишет себе сам игрок, поэтому перевод подставляется в момент события.
    ("Подключено", "Connected", "Verbunden", "Підключено"),
    ("Соединение разорвано", "Connection dropped", "Verbindung getrennt", "З'єднання розірвано"),
    ("Соединение потеряно", "Connection lost", "Verbindung verloren", "З'єднання втрачено"),
    ("Ошибка сокета", "Socket error", "Socket-Fehler", "Помилка сокета"),
    ("Неверный адрес. Пример: 192.168.1.5", "Wrong address. Example: 192.168.1.5", "Ungültige Adresse. Beispiel: 192.168.1.5", "Невірна адреса. Приклад: 192.168.1.5"),
    ("Ошибка сети: {0}", "Network error: {0}", "Netzwerkfehler: {0}", "Помилка мережі: {0}"),
    ("Подключаемся к {0}…", "Connecting to {0}…", "Verbinde mit {0}…", "Підключаємося до {0}…"),
    ("Не удалось открыть порт {0}: {1}", "Could not open port {0}: {1}", "Port {0} konnte nicht geöffnet werden: {1}", "Не вдалося відкрити порт {0}: {1}"),
    ("Не удалось подключиться: {0}", "Could not connect: {0}", "Verbindung fehlgeschlagen: {0}", "Не вдалося підключитися: {0}"),
    ("В игре {0}. Кто-то ещё может подключиться. Ваш адрес: {1}:{2}", "{0} in the game. Someone else can still join. Your address: {1}:{2}", "{0} im Spiel. Weitere können noch beitreten. Eure Adresse: {1}:{2}", "{0} у грі. Хтось ще може підключитися. Ваша адреса: {1}:{2}"),
    ("Ожидаем друзей… Ваш адрес: {0}:{1}", "Waiting for friends… Your address: {0}:{1}", "Warten auf Freunde… Eure Adresse: {0}:{1}", "Очікуємо на друзів… Ваша адреса: {0}:{1}"),
];
