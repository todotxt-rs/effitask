use gtk::prelude::*;
use gtk::{gio, glib};
use relm4::ComponentController as _;

#[derive(Debug)]
pub enum MsgInput {
    SelectionChange(Vec<u32>),
    UpdateFilters(Vec<(String, (u32, u32))>),
    UpdateTasks(Vec<crate::tasks::Task>),
}

#[derive(Debug)]
pub enum MsgOutput {
    Complete(Box<crate::tasks::Task>),
    Edit(Box<crate::tasks::Task>),
    Filters(Vec<String>),
}

pub struct Model {
    filters: crate::Graph,
    tasks: relm4::Controller<super::tasks::Model>,
}

impl Model {
    fn update_filters(&mut self, widgets: &ModelWidgets, filters: Vec<(String, (u32, u32))>) {
        let Some(selection) = widgets
            .list_view
            .model()
            .and_downcast::<gtk::MultiSelection>()
        else {
            return;
        };

        let Some(model) = selection.model().and_downcast::<gtk::TreeListModel>() else {
            return;
        };

        let Ok(store) = model.model().downcast::<gio::ListStore>() else {
            return;
        };

        self.filters = crate::Graph::from(filters);

        store.remove_all();

        for node in &self.filters.nodes {
            store.append(&glib::BoxedAnyObject::new(node.clone()));
        }
    }

    fn update_tasks(&self, tasks: Vec<crate::tasks::Task>) {
        self.tasks.emit(super::tasks::MsgInput::Update(tasks));
    }

    fn tree_list_create(item: &glib::Object) -> Option<gio::ListModel> {
        let store = gio::ListStore::new::<glib::BoxedAnyObject>();

        let row = item.downcast_ref::<glib::BoxedAnyObject>()?;
        let node = row.borrow::<crate::graph::Node>();

        for child in &node.children {
            store.append(&glib::BoxedAnyObject::new(child.clone()));
        }

        Some(store.upcast())
    }
}

#[relm4::component(pub)]
impl relm4::Component for Model {
    type CommandOutput = ();
    type Init = ();
    type Input = MsgInput;
    type Output = MsgOutput;

    fn init(
        _: Self::Init,
        root: Self::Root,
        sender: relm4::ComponentSender<Self>,
    ) -> relm4::ComponentParts<Self> {
        let tasks = crate::widgets::tasks::Model::builder()
            .launch(().into())
            .forward(sender.output_sender(), |output| match output {
                super::task::MsgOutput::Complete(task) => MsgOutput::Complete(task),
                super::task::MsgOutput::Edit(task) => MsgOutput::Edit(task),
            });

        let model = Self {
            tasks,
            filters: crate::Graph::new(),
        };

        let widgets = view_output!();

        let store = gio::ListStore::new::<glib::BoxedAnyObject>();
        let tree_list_model = gtk::TreeListModel::new(store, false, true, Self::tree_list_create);
        let selection = gtk::MultiSelection::new(Some(tree_list_model));
        selection.connect_selection_changed(move |selection, _, _| {
            let mut filters = Vec::new();
            let bitset = selection.selection();
            let Some((iter, item)) = gtk::BitsetIter::init_first(&bitset) else {
                sender.input(MsgInput::SelectionChange(filters));
                return;
            };

            filters.push(item);
            for item in iter {
                filters.push(item);
            }

            sender.input(MsgInput::SelectionChange(filters));
        });

        widgets.list_view.set_model(Some(&selection));

        let factory = gtk::SignalListItemFactory::new();
        factory.connect_setup(|_, object| {
            let Some(list_item) = object.downcast_ref::<gtk::ListItem>() else {
                return;
            };

            let expander = gtk::TreeExpander::new();
            list_item.set_child(Some(&expander));

            let vbox = gtk::Box::new(gtk::Orientation::Vertical, 0);
            expander.set_child(Some(&vbox));

            let label = gtk::Label::new(None);
            vbox.append(&label);

            let progress = gtk::ProgressBar::new();
            vbox.append(&progress);
        });
        factory.connect_bind(|_, object| {
            let Some(list_item) = object.downcast_ref::<gtk::ListItem>() else {
                return;
            };

            let Some(row) = list_item.item().and_downcast::<gtk::TreeListRow>() else {
                return;
            };

            let Some(item) = row.item().and_downcast::<glib::BoxedAnyObject>() else {
                return;
            };

            let Some(expander) = list_item.child().and_downcast::<gtk::TreeExpander>() else {
                return;
            };

            let Some(vbox) = expander.child().and_downcast::<gtk::Box>() else {
                return;
            };

            let Some(label) = vbox.first_child().and_downcast::<gtk::Label>() else {
                return;
            };

            let Some(progress) = vbox.last_child().and_downcast::<gtk::ProgressBar>() else {
                return;
            };

            let node = item.borrow::<crate::graph::Node>();

            expander.set_list_row(Some(&row));

            if node.children.is_empty() {
                expander.set_hide_expander(true);
            }

            label.set_text(&node.title());
            label.set_tooltip_text(Some(&node.tooltip()));

            progress.set_fraction(node.progress());
        });
        widgets.list_view.set_factory(Some(&factory));

        relm4::ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        msg: Self::Input,
        sender: relm4::ComponentSender<Self>,
        _: &Self::Root,
    ) {
        use MsgInput::*;

        match msg {
            SelectionChange(selections) => {
                let Some(selection) = widgets
                    .list_view
                    .model()
                    .and_downcast::<gtk::MultiSelection>()
                else {
                    return;
                };

                let Some(model) = selection.model().and_downcast::<gtk::TreeListModel>() else {
                    return;
                };

                let filters = selections
                    .into_iter()
                    .filter_map(|x| {
                        let row = model.row(x)?;
                        let item = row.item().and_downcast::<glib::BoxedAnyObject>()?;

                        Some(item.borrow::<crate::graph::Node>().filter.clone())
                    })
                    .collect();

                sender.output(MsgOutput::Filters(filters)).ok();
            }
            UpdateTasks(tasks) => self.update_tasks(tasks),
            UpdateFilters(filters) => self.update_filters(widgets, filters),
        }
    }

    view! {
        gtk::Paned {
            set_orientation: gtk::Orientation::Horizontal,
            set_position: 200,
            set_wide_handle: true,

            #[wrap(Some)]
            set_start_child = &gtk::ScrolledWindow {
                set_policy: (gtk::PolicyType::Never, gtk::PolicyType::Automatic),

                #[name = "list_view"]
                gtk::ListView {
                    //connect_row_activated => |treeview, path, _| Self::select_range(treeview, path),
                },
            },
            #[wrap(Some)]
            set_end_child = &gtk::ScrolledWindow {
                set_child: Some(model.tasks.widget()),
            },
        }
    }
}
