use gtk::prelude::*;
use std::collections::BTreeMap;

#[derive(Debug)]
pub enum MsgInput {
    Add,
    Delete,
    Set(BTreeMap<String, String>),
}

macro_rules! column {
    ($ident:ident, $field:ident) => {
        struct $ident;

        impl relm4::typed_view::column::RelmColumn for $ident {
            type Root = gtk::EditableLabel;
            type Widgets = ();
            type Item = Row;

            const COLUMN_NAME: &'static str = stringify!($field);

            fn setup(_: &gtk::ListItem) -> (Self::Root, Self::Widgets) {
                let label = gtk::EditableLabel::new("");
                label.set_hexpand(true);

                (label, ())
            }

            fn bind(item: &mut Self::Item, _widgets: &mut Self::Widgets, root: &mut Self::Root) {
                use relm4::RelmObjectExt as _;

                root.add_binding(&item.$field, "text");
            }
        }
    };
}

column!(NameColumn, name);
column!(ValueColumn, value);

#[derive(Default)]
struct Row {
    value: relm4::binding::StringBinding,
    name: relm4::binding::StringBinding,
}

impl Row {
    fn new(value: &str, name: &str) -> Self {
        Self {
            value: relm4::binding::StringBinding::new(value),
            name: relm4::binding::StringBinding::new(name),
        }
    }
}

#[derive(Default)]
pub struct Model {
    typed_column_view: relm4::typed_view::column::TypedColumnView<Row, gtk::MultiSelection>,
}

impl Model {
    pub fn keywords(&self) -> BTreeMap<String, String> {
        let mut btree = BTreeMap::new();

        for item in self.typed_column_view.iter() {
            btree.insert(item.borrow().value.value(), item.borrow().name.value());
        }

        btree
    }

    fn add(&mut self) {
        self.typed_column_view.append(Row::default());
    }

    fn delete(&mut self) {
        let selection = &self.typed_column_view.selection_model;
        let bitset = selection.selection();
        let Some((iter, item)) = gtk::BitsetIter::init_first(&bitset) else {
            return;
        };

        self.typed_column_view.remove(item);

        for item in iter {
            self.typed_column_view.remove(item);
        }
    }

    fn set(&mut self, keywords: BTreeMap<String, String>) {
        self.typed_column_view.clear();

        for (name, value) in keywords {
            self.typed_column_view.append(Row::new(&name, &value));
        }
    }
}

#[relm4::component(pub)]
impl relm4::Component for Model {
    type CommandOutput = ();
    type Init = BTreeMap<String, String>;
    type Input = MsgInput;
    type Output = ();

    fn init(
        _: Self::Init,
        root: Self::Root,
        sender: relm4::ComponentSender<Self>,
    ) -> relm4::ComponentParts<Self> {
        let mut typed_column_view = relm4::typed_view::column::TypedColumnView::new();
        typed_column_view.append_column::<NameColumn>();
        typed_column_view.append_column::<ValueColumn>();

        let model = Self { typed_column_view };

        let column_view = &model.typed_column_view.view;

        let widgets = view_output!();

        relm4::ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        _: &mut Self::Widgets,
        msg: Self::Input,
        _: relm4::ComponentSender<Self>,
        _: &Self::Root,
    ) {
        use MsgInput::*;

        match msg {
            Add => self.add(),
            Delete => self.delete(),
            Set(keywords) => self.set(keywords),
        }
    }

    view! {
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            gtk::ScrolledWindow {
                set_height_request: 150,
                set_policy: (gtk::PolicyType::Never, gtk::PolicyType::Automatic),

                #[local_ref]
                column_view -> gtk::ColumnView {
                    set_hexpand: true,
                    set_vexpand: true,
                },
            },
            gtk::ActionBar {
                pack_start = &gtk::Button {
                    set_icon_name: "list-add",
                    connect_clicked => MsgInput::Add,
                },
                pack_start = &gtk::Button {
                    set_icon_name: "list-remove",
                    connect_clicked => MsgInput::Delete,
                },
            },
        },
    }
}
