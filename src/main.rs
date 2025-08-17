use askama::Template;
use rules_derive::rules_derive;

fn main() {
    let email = Email {
        user: "you",
    };

    println!("subject: {:?}", email.subject().unwrap());
    println!("from: {:?}", email.from().unwrap());
    println!("to: {:?}", email.to().unwrap());
}

trait EmailData {
    fn subject(&self) -> askama::Result<String>;
    fn from(&self) -> askama::Result<String>;
    fn to(&self) -> askama::Result<String>;
}

macro_rules! EmailData {
    (
        $attrs:tt
        $vis:vis $tystyle:ident $name:ident
        (($ty:ty) ($($generics_bindings:tt)*) where ($($generics_where:tt)*))
        $body:tt
    ) => {
        impl $($generics_bindings)* EmailData for $ty where $($generics_where)* {
            fn subject(&self) -> askama::Result<String> {
                self.as_subject().render()
            }

            fn from(&self) -> askama::Result<String> {
                self.as_from().render()
            }

            fn to(&self) -> askama::Result<String> {
                self.as_to().render()
            }
        }
    }
}

#[derive(Debug, Clone, Template)]
#[template(path = "email.html", blocks = ["subject", "from", "to"])]
#[rules_derive(EmailData)]
struct Email<'a> {
    user: &'a str,
}
