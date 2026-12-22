# Графики интервалов печати: человек против `TypeText`

Сравнивает интервалы между нажатиями (IKI, key-down → key-down) при реальной
печати и в сгенерированной `TypeText` по профилю, подогнанному к той же записи.
Модель описана в `src/monkey/profile/typing.rs`.

## 1. Записать печать

```sh
BUSYMONKEY_TYPING_DUMP=$PWD/target/typing-plots/real.tsv dx serve --desktop
```

Во вкладке **Templates** начать запись, открыть IDE или редактор и печатать
несколько минут: текст, код, что угодно. Нажать **Stop** и **Save**. При
сохранении профиля нажатия пишутся в `real.tsv`. Без переменной окружения
дамп выключен.

## 2. Сгенерировать и нарисовать

```sh
BUSYMONKEY_TYPING_DUMP=$PWD/target/typing-plots/real.tsv \
  cargo test --features desktop export_typing_intervals -- --ignored --nocapture
python3 tools/typing_plots/plot.py
```

Тест подгоняет профиль, печатает тем же профилем весь набранный текст и пишет
`target/typing-plots/intervals.csv` и `profile.json`. Скрипт рисует
`docs/typing-plots/intervals.png`:

- верхний ряд: распределения IKI внутри слов и между словами, в заголовке
  подогнанные параметры;
- нижний ряд: IKI против предыдущего IKI, это авторегрессионная часть модели.

Интервалы длиннее 5 с считаются перерывом и не учитываются, Backspace,
стрелки и шорткаты разрывают серию.
