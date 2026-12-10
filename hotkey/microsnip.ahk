#Requires AutoHotkey v2.0
#SingleInstance Force

^!s::{
    exe := A_ScriptDir "\..\target\release\microsnip.exe"

    if FileExist(exe) {
        Run('"' exe '"')
    }
}
