# Rust 2D Engine (egui + eframe)

Ten projekt to prosty silnik 2D napisany w Rust, wykorzystujący `eframe/egui` jako edytor oraz runtime. Pozwala na tworzenie sceny, testowanie jej w czasie rzeczywistym i definiowanie logiki gry bez wychodzenia z aplikacji.

Silnik łączy w jednym miejscu **edytor poziomów** i **tryb gry (play mode)**.

---

##  Główne założenia

Projekt opiera się na kilku prostych ideach:

- scena jest centralną strukturą przechowującą cały świat gry
- obiekty (blok, item, postać) są przechowywane w scenie
- logika gry jest oparta o system **interakcji (event system)**
- edytor i runtime działają na tej samej strukturze, ale runtime używa jej kopii

---

## 🌍 Scene

`Scene` to główna struktura świata gry.

Przechowuje:
- bloki (`Block`) – elementy świata, często kolizyjne
- itemy (`Item`) – obiekty interaktywne i pick-upy
- postać gracza (`Character`)
- zmienne globalne (`variables`)
- siatki przestrzenne (spatial grid) do optymalizacji kolizji

Dodatkowo scene zarządza:
- dodawaniem i usuwaniem obiektów
- aktualizacją gridów przestrzennych
- systemem pick-upów i inventory

---

## 📦 System spatial grid

Świat jest dzielony na komórki (`cell_size`), aby:
- przyspieszyć wykrywanie kolizji
- ograniczyć sprawdzanie tylko do pobliskich obiektów

---

## 🎮 Tryb gry i edytor

Aplikacja działa w dwóch trybach:

### 🛠 Edit mode
Pozwala:
- dodawać bloki i itemy
- usuwać obiekty
- tworzyć zmienne
- budować interakcje

### ▶ Play mode
- kopiuje aktualną scenę
- uruchamia symulację
- obsługuje input (WASD, skok)
- wykonuje interakcje w czasie rzeczywistym

---

## 🧠 System interakcji

Najważniejsza część silnika.

Interakcja składa się z dwóch elementów:

### 🔹 Triggery (warunki)
Określają kiedy interakcja się uruchamia:
- kolizja z obiektem
- wciśnięcie klawisza
- dystans do obiektu
- podniesienie itemu
- wartość zmiennej

### 🔹 Efekty (akcje)
Co się dzieje po aktywacji:
- edycja obiektu
- usunięcie obiektu
- zmiana zmiennych
  - `SetVariable`
  - `IncrementVariable`

Efekty mogą być łączone w sekwencje , co pozwala budować bardziej złożone logiki.

---

##  Postać gracza

Gracz obsługuje:
- ruch WASD
- skok
- inventory (zbieranie itemów)
- interakcje z obiektami i światem

---

##  Struktura projektu

Kod jest podzielony na kilka głównych modułów:

- **scene.rs** – logika świata i obiektów
- **ui.rs** – edytor oparty o egui
- **systems.rs** – systemy gry (ruch, input, interakcje)
- **engine.rs** – parsery i most między UI a sceną

---

##  UI (egui editor)

Edytor pozwala na:

- zarządzanie blokami i itemami
- tworzenie zmiennych
- budowanie interakcji krok po kroku
- podgląd sceny w czasie rzeczywistym

UI jest podzielone na zakładki:
- **Ogólne** – obiekty i scena
- **Interakcje** – system eventów

---

