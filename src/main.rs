// ARTTE, another rust terminal text-editor. Build to edit files on the terminal.
//  Copyright (C) 2026  Caio Bernardo

//  This program is free software: you can redistribute it and/or modify
//  it under the terms of the GNU General Public License as published by
//  the Free Software Foundation, either version 3 of the License, or
//  (at your option) any later version.

//  This program is distributed in the hope that it will be useful,
//  but WITHOUT ANY WARRANTY; without even the implied warranty of
//  MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
//  GNU General Public License for more details.

//  You should have received a copy of the GNU General Public License
//  along with this program.  If not, see <https://www.gnu.org/licenses/>.

mod buffer;
mod editor;
mod terminal;
mod view;

use editor::Editor;

fn main() {
    let mut editor = Editor::default();
    editor.run();
}
