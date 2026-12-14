use std::fs;

#[derive(PartialEq)]
enum Show {
    Low,
    Time,
    Value,
}

const FANPATH: &str = "/sys/module/custom_fan_speed/parameters/max";
const TURBOPATH: &str = "/sys/devices/system/cpu/intel_pstate/no_turbo";

rs::cli! {
    => if args().count() == 1 { println!("{}{} {}\x1b[0m", dec().0, dec().1, lvl()); exit(0); };

    "fan load" fl => spawn!("make", "-C", envg!(DOT "firmware"))
    "fan set"  fs { level: i8 } => setfan(level)
    "fan get"  fg => print!("{}", getfan())
    "fan cycl" fy => setfan(getfan().trim().parse::<i8>().map(|x| if x == 4 { -1 } else { x+1}).unwrap_or(-1))
    "fan auto" fa => setfan(-1)

    "turbo get"   tg => spawn!("cat", TURBOPATH)
    "turbo start" ta => sudow!(0, TURBOPATH)
    "turbo stop"  to => sudow!(1, TURBOPATH)

    "power pref" ps { pref: String } => for i in 0..20 {
        sudow!(pref, format!("/sys/devices/system/cpu/cpu{i}/cpufreq/energy_performance_preference"));
    }
    "power get"  pg => for i in 0..20 {
        spawn!("cat", format!("/sys/devices/system/cpu/cpu{i}/cpufreq/energy_performance_preference"));
    }
    "power vals" pv => spawn!("cat", "/sys/devices/system/cpu/cpu0/cpufreq/energy_performance_available_preferences")

    notif => notif(Show::Time)
    check => notif(Show::Low)
    activeloop { sec: u64 } => loop {
        if stat() == "Discharging" && lvl() <= 10 {
            spawn!("sudo", "zzz");
        } else if spawn!("date", "+%H"; output: 1).trim().parse::<u32>().unwrap() >= 20 {
            err_notif("Time is up, shutting down in 2 minutes");
            Ti::MIN.slp();
            err_notif("Time is up, shutting down in 1 minute");
            Ti::MIN.slp();
            spawn!("sudo", "kill", "-USR1", "1");
        }
        notif(Show::Value);
        Ti::SEC.mul(sec).slp();
    }
    daemon { sec: u64 = 300 } => spawn!("setsid", "-f", args().next().unwrap(), "activeloop", sec)


    ;
    lvl: u32 => fs::read_to_string("/sys/class/power_supply/BAT1/capacity")
                    .unwrap().trim().parse().unwrap()
    stat: String => fs::read_to_string("/sys/class/power_supply/BAT1/status").unwrap()
    dec: (&'static str, &'static str) => match stat().trim() {
        "Discharging" => ("\x1b[31m", "🪫"),
        "Charging" => ("\x1b[32m", "🔋"),
        "Full" => ("\x1b[35m", "💥"),
        _ => ("\x1b[36m","❓")
    }
    notif show: Show => if stat().trim() == "Discharging" && lvl() <= 10 {
            spawn!("sudo", "zzz");
        } else if stat().trim() == "Discharging" && lvl() <= 20 {
            err_notif(&format!("Battery low: {}%", lvl()));
        } else if show == Show::Time {
            spawn!("herbe", format!("{}% ({})", lvl(), spawn!("date", "+%D %T"; output: 1).trim()))
        } else if show == Show::Value {
            spawn!("herbe", "em:", format!("{}{}", dec().1, lvl()))
        }
    setfan level: i8 => sudow!(level, FANPATH)
    getfan: String => spawn!("cat", FANPATH; output: 1)
}
