use leptos::prelude::*;
use leptos::{logging::log};

fn main() {
    mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    let (task_title, set_task_title) = signal(Item::default());

    let (tasks, set_tasks) = signal(Vec::<Item>::new());
    
    let (count, set_count) = signal(0);

      log!("The current count is: {}", count.get());
    // logging::log!(tasks.get());

      let on_click = move |_| { // move use for closure to take ownership of the variable which capture from env 
        log!("Button clicked!");
        set_count.set(count.get() + 1);

        set_tasks.write().push(Item {
            id: count.get(),
            title: task_title.get().title,
            description: task_title.get().description,
        })
    };

    let on_delete = move |id| {
        log!("Delete clicked!");
        set_tasks.write().retain(|task| task.id != id);
        set_count.set(count.get() - 1);
    };

    view! { 
        <div>
            // <div>List of Items</div>
            
            <input type="text" 
            on:input=move|event| {
                set_task_title.write().title = event_target_value(&event);
            }
            placeholder="Type something..." />
            <br/>
            <textarea
            on:input=move|event| {
                set_task_title.write().description = event_target_value(&event);
            }
            >
            </textarea>
            <br/>
            <button on:click=on_click
                        
            >Submit</button>

            <div>
                <For
                each= move || tasks.get()
                key = |task| task.id
                children= move |task| view! { 
                    <div>
                    <p>
                    {task.title}
                    </p>
                    <p>
                    {task.description}
                    </p>
                    <button on:click= move |_| on_delete(task.id) >Delete</button>
                    </div> }
                />
            </div>
            
        </div>  
    }
}   

#[derive(Clone, Default)]
struct Item {
    id: u32,
    title: String,
    description: String,
}
