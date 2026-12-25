-- Guión narrativo en Lua 5.5.1 conectado a los eventos del motor en Rust.
-- Define las transiciones exactas de la historia basada en el meme de agarrar la pala.

global Story = {
    -- Etapas exactas en orden lineal hasta desbloquear el paseo libre
    stages = {
        WAKE_UP_KNOCK = {
            objective_key = "obj_exit_bedroom",
            dialogue_key  = "dlg_wake_up",
            door_bedroom_locked = false,
            door_front_locked   = true,
            objective_icon = "svg/icon_door.svg",
            on_enter = "play_door_knock_loop",
        },
        OPEN_FRONT_DOOR = {
            objective_key = "obj_open_front_door",
            dialogue_key  = "dlg_hallway_knock",
            door_bedroom_locked = false,
            door_front_locked   = false,
            objective_icon = "svg/icon_door.svg",
            on_enter = "stop_door_knock_loop",
        },
        PICKUP_BOX = {
            objective_key = "obj_pickup_box",
            dialogue_key  = "dlg_empty_porch",
            door_front_stays_open = true,
            objective_icon = "svg/icon_box.svg",
            on_enter = "play_door_creak",
        },
        GO_TO_KITCHEN = {
            objective_key = "obj_go_kitchen",
            dialogue_key  = "dlg_forgot_door",
            carrying_box  = true,
            door_front_stays_open = true,
            objective_icon = "svg/icon_box.svg",
            on_enter = "play_box_pickup",
        },
        OPEN_BOX_REVEAL = {
            objective_key = "obj_open_box",
            dialogue_key  = "dlg_open_kitchen_box",
            carrying_box  = false,
            door_front_stays_open = true,
            objective_icon = "svg/icon_box.svg",
            on_enter = "place_box_on_island",
        },
        SPADE_SHOCK = {
            objective_key = "obj_spade_panic",
            dialogue_key  = "dlg_its_a_shovel",
            spade_visible = true,
            zoom_duration_s = 2.4,
            trigger_auto_backstep = true,
            backstep_distance_m = 1.05,
            backstep_duration_s = 0.85,
            door_front_stays_open = true,
            objective_icon = "svg/icon_spade_alert.svg",
            on_enter = "play_dramatic_sting",
        },
        PHONE_RINGING = {
            objective_key = "obj_find_phone",
            dialogue_key  = "dlg_phone_ringing",
            spade_visible = true,
            flashlight_disabled = true,
            door_front_stays_open = true,
            objective_icon = "svg/icon_phone.svg",
            on_enter = "play_phone_ring_loop",
        },
        HANG_UP_CALL = {
            objective_key = "obj_hang_up",
            dialogue_key  = "dlg_spade_calling",
            spade_visible = true,
            flashlight_disabled = true,
            holding_phone = true,
            door_front_stays_open = true,
            objective_icon = "svg/icon_phone.svg",
            on_enter = "show_incoming_call",
        },
        CLOSE_FRONT_DOOR = {
            objective_key = "obj_close_front_door",
            dialogue_key  = "dlg_remember_door",
            spade_visible = true,
            flashlight_disabled = true,
            door_front_stays_open = true,
            shovels_approaching = true,
            objective_icon = "svg/icon_door.svg",
            on_enter = "approach_shovels",
        },
        DOOR_CLOSE_CUTSCENE = {
            objective_key = "obj_shovels_outside",
            dialogue_key  = "dlg_shovels_closing",
            spade_visible = true,
            flashlight_disabled = true,
            door_close_duration_s = 1.9,
            objective_icon = "svg/icon_spade_alert.svg",
            on_enter = "slam_front_door",
        },
        ESCAPE_WINDOW = {
            objective_key = "obj_escape_window",
            dialogue_key  = "dlg_job_app_blackout",
            spade_visible = true,
            flashlight_disabled = true,
            power_out = true,
            job_chase = true,
            objective_icon = "svg/icon_window.svg",
            on_enter = "trigger_blackout_and_chase",
        },
        CAUGHT_BY_SHOVELS = {
            objective_key = "obj_caught_shovels",
            dialogue_key  = "dlg_caught_shovels",
            shovels_approaching = true,
            objective_icon = "svg/icon_spade_alert.svg",
            on_enter = "play_scream",
        },
        CAUGHT_BY_JOB = {
            objective_key = "obj_caught",
            dialogue_key  = "dlg_caught_job",
            power_out = true,
            objective_icon = "svg/icon_spade_alert.svg",
            on_enter = "play_scream",
        },
        WINDOW_TRIP_CINEMATIC = {
            objective_key = "obj_window_trip",
            dialogue_key  = "dlg_window_trip",
            power_out = true,
            cinematic_duration_s = 6.45,
            objective_icon = "svg/icon_window.svg",
            on_enter = "start_window_trip",
        },
        NIGHTMARE_JUMPSCARE = {
            objective_key = "obj_jumpscare",
            dialogue_key  = "dlg_jumpscare",
            power_out = true,
            jumpscare_duration_s = 1.65,
            objective_icon = "svg/icon_spade_alert.svg",
            on_enter = "trigger_nightmare_jumpscare",
        },
        DREAM_CITY_ROAM = {
            objective_key = "obj_dream_city",
            dialogue_key  = "dlg_dream_city",
            spade_visible = true,
            power_out = true,
            city_unlocked = true,
            objective_icon = "svg/icon_window.svg",
            on_enter = "unlock_dream_city",
        },
        CHAPALA_ENTER_CUTSCENE = {
            objective_key = "obj_chapala_cutscene",
            dialogue_key  = "dlg_chapala_spot",
            spade_visible = true,
            power_out = true,
            city_unlocked = true,
            objective_icon = "svg/icon_spade_alert.svg",
            on_enter = "play_chapala_cutscene",
        },
        CHAPALA_ESCAPE = {
            objective_key = "obj_chapala_escape",
            dialogue_key  = "dlg_chapala_run",
            spade_visible = true,
            power_out = true,
            city_unlocked = true,
            job_chase = true,
            objective_icon = "svg/icon_spade_alert.svg",
            on_enter = "start_chapala_chase",
        },
        CHAPALA_SCREAMER = {
            objective_key = "obj_chapala_screamer",
            dialogue_key  = "dlg_jumpscare",
            spade_visible = true,
            power_out = true,
            city_unlocked = true,
            objective_icon = "svg/icon_spade_alert.svg",
            on_enter = "trigger_chapala_screamer",
        },
        WORK_METER_FULL = {
            objective_key = "obj_work_full",
            dialogue_key  = "dlg_work_full",
            power_out = true,
            city_unlocked = true,
            objective_icon = "svg/icon_spade_alert.svg",
            on_enter = "trigger_work_gameover",
        },
        ESCAPED = {
            objective_key = "obj_escaped",
            dialogue_key  = "dlg_escaped_window",
            power_out = true,
            objective_icon = "svg/icon_window.svg",
            on_enter = "unlock_victory",
        },
        FREE_ROAM = {
            objective_key = "obj_free_roam",
            dialogue_key  = "dlg_free_roam",
            spade_visible = true,
            door_front_stays_open = true,
            objective_icon = "svg/icon_spade_alert.svg",
            on_enter = "unlock_free_roam",
        },
    },
}

-- Devuelve la siguiente etapa ante un evento emitido por el motor Rust
function Story.next_stage(current, event)
    if current == "WAKE_UP_KNOCK" and event == "bedroom_door_opened" then
        return "OPEN_FRONT_DOOR"
    elseif current == "OPEN_FRONT_DOOR" and event == "front_door_opened" then
        return "PICKUP_BOX"
    elseif current == "PICKUP_BOX" and event == "box_picked_up" then
        return "GO_TO_KITCHEN"
    elseif current == "GO_TO_KITCHEN" and event == "box_placed_kitchen" then
        return "OPEN_BOX_REVEAL"
    elseif current == "OPEN_BOX_REVEAL" and event == "box_opened" then
        return "SPADE_SHOCK"
    elseif current == "SPADE_SHOCK" and event == "backstep_finished" then
        return "PHONE_RINGING"
    elseif current == "PHONE_RINGING" and event == "phone_picked_up" then
        return "HANG_UP_CALL"
    elseif current == "HANG_UP_CALL" and event == "call_hung_up" then
        return "CLOSE_FRONT_DOOR"
    elseif current == "CLOSE_FRONT_DOOR" and event == "front_door_slam_started" then
        return "DOOR_CLOSE_CUTSCENE"
    elseif current == "CLOSE_FRONT_DOOR" and event == "caught_by_shovels" then
        return "CAUGHT_BY_SHOVELS"
    elseif current == "DOOR_CLOSE_CUTSCENE" and event == "door_cutscene_finished" then
        return "ESCAPE_WINDOW"
    elseif current == "ESCAPE_WINDOW" and event == "caught_by_job" then
        return "CAUGHT_BY_JOB"
    elseif current == "ESCAPE_WINDOW" and event == "window_escaped" then
        return "WINDOW_TRIP_CINEMATIC"
    elseif current == "WINDOW_TRIP_CINEMATIC" and event == "trip_jumpscare_triggered" then
        return "NIGHTMARE_JUMPSCARE"
    elseif current == "NIGHTMARE_JUMPSCARE" and event == "jumpscare_recovered" then
        return "DREAM_CITY_ROAM"
    elseif current == "DREAM_CITY_ROAM" and event == "entered_chapala" then
        return "CHAPALA_ENTER_CUTSCENE"
    elseif current == "CHAPALA_ENTER_CUTSCENE" and event == "chapala_cutscene_finished" then
        return "CHAPALA_ESCAPE"
    elseif current == "CHAPALA_ESCAPE" and event == "chapala_caught_screamer" then
        return "CHAPALA_SCREAMER"
    elseif current == "CHAPALA_ESCAPE" and event == "work_meter_depleted" then
        return "WORK_METER_FULL"
    elseif current == "CHAPALA_SCREAMER" and event == "chapala_screamer_ended" then
        return "CHAPALA_ESCAPE"
    elseif current == "CHAPALA_SCREAMER" and event == "work_meter_depleted" then
        return "WORK_METER_FULL"
    end
    return current
end

return Story
