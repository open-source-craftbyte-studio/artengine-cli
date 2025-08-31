pub fn start_bat_file() -> String {
   "jre\\bin\\java.exe -XX:+UseZGC -Xms4096m -Xmx4096m -jar game.jar".to_string()
}