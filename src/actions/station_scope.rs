use crate::models::User;

pub fn allowed_stations(user: &User) -> Option<Vec<String>> {
    if user.is_admin() {
        return None;
    }

    let stations = user.assigned_stations_list();
    if stations.iter().any(|station| station == "All Stations") {
        None
    } else {
        Some(stations)
    }
}

pub fn ensure_station_access(user: &User, station_id: &str) -> laravel::Result<()> {
    if !user.can_access_station(station_id) {
        laravel::abort!(403, "You are not assigned to station {station_id}.");
    }

    Ok(())
}
