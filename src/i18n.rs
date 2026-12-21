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
    ("Диспетчерская раздаёт работу сама.", "The dispatcher assigns work by itself.", "Die Leitstelle teilt die Arbeit selbst zu.", "Диспетчерська роздає роботу сама."),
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
];
