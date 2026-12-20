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
            trigger_auto_backstep = true,
            backstep_distance_m = 1.05,
            backstep_duration_s = 0.85,
            door_front_stays_open = true,
            objective_icon = "svg/icon_spade_alert.svg",
            on_enter = "play_dramatic_sting",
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
        return "FREE_ROAM"
    end
    return current
end

return Story
