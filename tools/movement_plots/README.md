# Графики движения мыши: человек против генераторов

Сравнивает реальное движение мыши с генераторами на тех же стартах и целях.
Bezier (#64) отдельно не рисуется: lognormal идёт по той же кривой Безье.

| Подпись | Откуда |
|---|---|
| Real | запись из вкладки Templates |
| Lognormal, master #74 | `state/lognormal.rs`, текущий `smooth_move` |
| Smoothstep | `state/smooth_move.rs`, прямая с smoothstep |

## 1. Записать движение

```sh
BUSYMONKEY_PATH_DUMP=$PWD/target/movement-plots/real.csv dx serve --desktop
```

Во вкладке **Templates** начать запись и 10–20 раз перевести курсор от одного
объекта на экране к другому, кликая левой кнопкой на каждом. Каждая пара
«клик → клик» становится одним перемещением. Нажать **Stop**. `PathDump`
(`record/storage/path_dump.rs`) пишет все движения без схлопывания.

## 2. Нарисовать

```sh
python3 tools/movement_plots/plot.py --real target/movement-plots/real.csv
```

Скрипт режет запись на перемещения, берёт 4 самых длинных и запускает
ignored-тест `export_movement_paths` (`state/plot.rs`): каждый алгоритм 5 раз
на тех же точках. Профиль пользователя подгоняется по той же записи, как при
Save; скорость берётся как расстояние / время реальных перемещений (см. ниже).
Картинки в `docs/movement-plots/`:

- `paths.png`: траектории, реальная и сгенерированные на одних осях;
- `speed.png`: скорость по времени;
- `metrics.png`: длительность, пиковая скорость и прямолинейность всех
  перемещений и прогонов. Крестик — прогон не дошёл до цели за 3× время человека.

Картинки в `docs/movement-plots/` нарисованы с `--lognormal-shift-ms 100`:
у lognormal отрезаны первые 100 мс, где курсор почти стоит из-за малого σ
(см. #79). Сдвиг косметический; без флага графики показывают алгоритм как есть.

Сырые данные этих картинок лежат в `docs/movement-plots/data/`:

| Файл | Что внутри |
|---|---|
| `real.csv` | запись от 12.12: `t` (Unix-время, с), `x`, `y`, `event` (`move`, `press_Left`, `release_Left`) |
| `segments.csv` | выбранные перемещения: старт `sx,sy` и цель `tx,ty` |
| `generated.csv` | прогоны генераторов: `algo`, `segment`, `run`, `t` (с от начала), `x`, `y`, цель `tx,ty`; без сдвига |

Перерисовать без `cargo`:

```sh
cp docs/movement-plots/data/generated.csv target/movement-plots/
python3 tools/movement_plots/plot.py --real docs/movement-plots/data/real.csv \
    --no-cargo --lognormal-shift-ms 100
```

Под WSLg события мыши приходят пачками с интервалом около 0.4 мс, и подгонка
из `trajectory.rs` даёт по ним частоту опроса 0.4 мс и скорость порядка
10⁶ px/s. Поэтому тест берёт скорость из `BUSYMONKEY_PLOT_SPEED`, а частоту
опроса меньше 2 мс заменяет на 10 мс.
