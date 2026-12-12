# Графики движения мыши: человек против алгоритмов

Рисует рядом траектории реального движения мыши и сгенерированные:

| Колонка | Откуда |
|---|---|
| Real | запись из вкладки Templates |
| Bezier | PR #64, `state/bezier_move.rs` |
| Acceleration physics | PR #63, `state/old_smooth.rs` |
| Straight smoothstep | master, `state/smooth_move.rs` |

## 1. Записать своё движение

```sh
BUSYMONKEY_PATH_DUMP=$PWD/target/movement-plots/real.csv dx serve --desktop
```

Открыть вкладку **Templates** и несколько раз (10–20) перевести курсор от одного
объекта на экране к другому, кликая левой кнопкой на каждом. Каждая пара
«клик → клик» становится одним перемещением. Нажать **Stop**.

`PathDump` (`src/monkey/record/storage/path_dump.rs`) пишет все движения без
схлопывания, в отличие от `TruncateMoves`. Без переменной окружения он выключен.

## 2. Нарисовать

```sh
python3 tools/movement_plots/plot.py --real target/movement-plots/real.csv
```

Скрипт:

1. режет запись на перемещения «клик → клик» (по умолчанию ≥ 200 px и ≤ 3 с);
2. берёт 4 самых длинных (`--rows`);
3. запускает генератор на тех же стартах и целях со средней скоростью из записи:
   `cargo test --features desktop export_movement_paths -- --ignored`;
4. пишет `target/movement-plots/paths.png` (траектории, точки через каждые 10 мс:
   чем гуще точки, тем медленнее) и `speed.png` (профиль скорости по нормированному
   времени).

Без `--real` рисуются только алгоритмы на четырёх фиксированных перемещениях.
`--no-cargo --generated file.csv` перерисовывает график без запуска генератора.

Нужны `python3`, `matplotlib` и `numpy`.

## Готовые графики

`docs/movement-plots/paths.png` и `speed.png`: 4 моих перемещения, алгоритмы на моей
средней скорости (~2000 px/s). Запись сделана под WSLg, события мыши там приходят
редко, поэтому реальные траектории разреженные.
