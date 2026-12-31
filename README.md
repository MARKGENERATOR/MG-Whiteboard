# MG Whiteboard

Бесплатная доска для рисования, заметок и схем на Rust для Windows 10/11 x64.

**Текущая версия: v2.01.27 r21.**

[Скачать последнюю версию](https://github.com/MARKGENERATOR/MG-Whiteboard/releases/latest)

## Возможности

- Бесконечный холст, плавный масштаб 10–1000%, перетаскивание и сетка.
- Маркеры, произвольные цвета, пипетка, ластик, заливка, линии и фигуры; сохранение пропорций.
- Редактируемый текст, вставка изображений и скриншотов из буфера обмена.
- Выделение, копирование, перемещение, изменение размера, отмена и повтор; выпрямление выбранных линий.
- Сохранение редактируемых проектов `.mgwb`, экспорт PNG/JPG/PDF, печать с предпросмотром и выбором сетки.
- Светлая и тёмная темы, встроенный LC-калькулятор с интерактивным графиком.
- Ручная проверка обновлений из официального репозитория.

## Демонстрация интерфейса

![Светлая тема](docs/screenshots/light.png)


## Использование и сборка

На странице релизов:

- **Portable** — `MG-Whiteboard-v2.01.27-r21-win-x64.zip`: распакуйте и запустите `MG-Whiteboard.exe`.
- **Setup** — `MG-Whiteboard-Setup-v2.01.27-r21-win-x64.exe`: установка для текущего пользователя, ярлык в меню «Пуск», обычное удаление через Windows.

Обе версии не требуют прав администратора. Исполняемые файлы не имеют независимой цифровой подписи; Windows может показать предупреждение об издателе.

Для сборки нужны Rust и MinGW-w64 (GNU x64, включая windres):

```sh
rustup target add x86_64-pc-windows-gnu
cargo build --locked --release --target x86_64-pc-windows-gnu
```

Полученный EXE: `target/x86_64-pc-windows-gnu/release/mg-whiteboard-rust.exe`. Проверки: `cargo test --locked --manifest-path smoke/Cargo.toml` и `cargo test --locked --manifest-path radio-smoke/Cargo.toml`. [Процесс выпуска](docs/RELEASING.md) · [Сборка установщика](installer/README.md).

## Разработчик и лицензия

**MARK GENERATOR** · [YouTube](https://www.youtube.com/@MARKGENERATOR)

Код проекта распространяется по [MIT](LICENSE). Сторонние библиотеки, шрифты и другие сторонние материалы сохраняют собственные лицензии: [уведомления](release-notices/THIRD-PARTY-NOTICES.md), [лицензии инструментов сборки](THIRD_PARTY_LICENSES/toolchain).
