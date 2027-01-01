//! The simulated router as the only device at home. A real search asks every
//! address of the network this computer is in, and no test may do that.

use pydeco::{
    Connector, DiscoverError, Fingerprint, FoundDeco, Login, PortCheckError, Router, RouterLink,
    SearchError, SignInError, SignedIn, Stop, Unit,
};

pub struct Home(pub Router);

impl Connector for Home {
    type Link = RouterLink;

    async fn search(&self) -> Result<Vec<FoundDeco>, SearchError> {
        Ok(vec![FoundDeco {
            address: std::net::Ipv4Addr::LOCALHOST,
            model: Some("X00".into()),
        }])
    }

    async fn discover(&self, address: &str) -> Result<Unit, DiscoverError> {
        self.0.discover(address).await
    }

    async fn check_port(&self, address: &str) -> Result<(), PortCheckError> {
        self.0.check_port(address).await
    }

    async fn sign_in<F, Fut>(
        &self,
        login: Login,
        before_password: F,
    ) -> Result<SignedIn<RouterLink>, SignInError>
    where
        F: FnOnce(Fingerprint) -> Fut + Send,
        Fut: Future<Output = Result<(), Stop>> + Send,
    {
        self.0.sign_in(login, before_password).await
    }
}
