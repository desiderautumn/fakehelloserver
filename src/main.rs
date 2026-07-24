fn main() {
    get(login);
}

use std::marker::PhantomData;
use std::task::Poll;

struct LoginAttempt {
  user_id: u64,
  password: String,
}

fn login(attempt: LoginAttempt) -> bool {
  todo!()
}

fn get<H, T, S>(handler: H)
where
    H: Handler<T, S>,
    T: 'static,
    S: Clone + Send + Sync + 'static,
{
    todo!()
}

trait Handler<T, S>:
    Clone
    + Send
    + Sync
    + Sized
    + 'static {
    type Future: Future<Output = Response> + Send + 'static;

    fn call(self, state: S) -> Self::Future;

    fn layer<L>(self, layer: L)
       where L: Layer<HandlerService<Self, T, S>> + Clone,
             L::Service: Service<Request> {
                 todo!()
    }

    fn with_state(self, state: S) -> HandlerService<Self, T, S> {
        todo!()
    }
}

#[derive(Clone)]
struct FakeResponse<T> {
    body: T,
}

type Response<T = ()> = FakeResponse<T>;

trait Layer<S> {
    type Service;

    fn layer(&self, inner: S) -> Self::Service;
}

struct HandlerService<H, T, S> {
    handler: H,
    state: S,
    _marker: PhantomData<fn() -> T>,
}

trait Service<Request> {
    type Response;
    type Error;
    type Future: Future<Output = Result<Self::Response, Self::Error>>;

    fn poll_ready(&mut self) -> Poll<Result<(), Self::Error>>;
    fn call(&mut self, req: Request) -> Self::Future;
}

#[derive(Clone)]
struct FakeRequest<T> {
    body: T,
}

type Request<T = ()> = FakeRequest<T>;
