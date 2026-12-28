app-name = Monnid
window-title = { $project } — { app-name }

welcome-title = Добро пожаловать в { app-name }
welcome-new-project = Создать проект
welcome-open-project = Открыть проект
welcome-open-folder = Открыть папку
welcome-recent = Недавние проекты
welcome-no-recent = Пока нет недавних проектов
welcome-skip = Пропустить настройку
welcome-continue = Продолжить

settings-title = Настройки
settings-language = Язык интерфейса
settings-theme = Тема интерфейса
settings-editor-font = Шрифт редактора
settings-font-size = Размер шрифта
settings-reduce-motion = Уменьшить анимацию

theme-system = Системная
theme-dark = Тёмная
theme-light = Светлая

action-save = Сохранить
action-cancel = Отмена
action-close = Закрыть
action-retry = Повторить

error-open-project = Не удалось открыть проект «{ $project }».

open-files =
    { $count ->
        [one] { $count } открытый файл
        [few] { $count } открытых файла
        [many] { $count } открытых файлов
       *[other] { $count } открытого файла
    }

untitled = Без имени
new-file = Новый файл
open-file = Открыть файл
explorer = Проводник
search = Поиск по проекту
search-hint = Текст для поиска
search-run = Найти
search-note = С учётом регистра · до 200 строк
find = Найти
replace = Заменить
replace-all = Заменить всё
next = Далее
no-results = Совпадений нет
refresh = Обновить
hide-panel = Показать или скрыть панель
wider = Расширить панель
narrower = Сузить панель
undo = Отменить правку
redo = Повторить правку
save-as = Сохранить как…
discard = Не сохранять
unsaved = Сохранить изменения перед закрытием?
conflict = Файл изменён, недоступен для записи или уже существует. Выбери новое имя через «Сохранить как».
too-large = В этой сборке можно открыть файл до 4 МиБ.
unsupported = Поддерживаются только текстовые файлы в UTF-8.
io-error = Ошибка работы с файлом
working = Выполняется…
ready = Готово
commands = Команды
command-hint = Введи название команды
start = Начало работы
no-folder = Открой папку, чтобы увидеть файлы.
empty-folder = Папка пуста.
line = Стр
column = Стлб
light = Светлая
dark = Тёмная
switch-theme = Сменить тему
switch-language = Сменить язык
decrease = Уменьшить шрифт
increase = Увеличить шрифт
terminal = Терминал
terminal-keys = Esc — скрыть · Ctrl+C — прервать · Page Up / Down — прокрутка
end-terminal = Завершить сеанс
hide-terminal = Скрыть терминал
input-error = Ввод в терминал недоступен.
cargo-run = Cargo ⋅ Запуск
cargo-check = Cargo ⋅ Проверка
cargo-test = Cargo ⋅ Тесты
git-status = Git ⋅ Статус
git-diff = Git ⋅ Изменения
new-folder = Новая папка
folder-name = Имя папки
create = Создать
go-line = Перейти к строке
line-number = Номер строки
bad-line = Укажи номер строки в пределах документа.
open-path = Открыть по пути
path-hint = Путь к файлу или папке
open = Открыть
line-ending-error = Смешанные или устаревшие окончания строк. Перед редактированием преобразуй файл в LF или CRLF.
limit-error = После этой правки файл превысит 4 МиБ.
settings-zoom = Масштаб интерфейса
zoom-out = Уменьшить масштаб
zoom-in = Увеличить масштаб
run-short = Запуск
lsp-loading = Индексация…
lsp-ready = rust-analyzer
lsp-offline = Сервер языка недоступен
problems = Проблемы
no-problems = В этом файле проблем не найдено
chat = ИИ-чат
chat-new = Новый чат
chat-model = Имя модели
chat-intro = Обсудить код
chat-privacy = Выбери сервер и укажи имя установленной модели. По Enter отправляются сообщения этого чата и прикреплённое выделение. Автоматического доступа к проекту и терминалу нет.
chat-you = Вы
chat-copy = Копировать
chat-error = Проверь подключение и модель
chat-attached = Выделение прикреплено
chat-no-selection = Выдели до 16 КиБ кода
chat-limit = Сообщение больше 32 КиБ
chat-placeholder = Спроси о коде…
chat-remove = Убрать выделение
chat-selection = + Выделение
chat-send = Отправить
chat-stop = Остановить
