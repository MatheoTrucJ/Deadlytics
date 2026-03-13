use reqwest::{Response, Error};

pub struct ReqwestHelper{
    base_url: String,
}

impl ReqwestHelper{
    pub fn new(base_url: String) -> Self{
        Self {
            base_url,
        }
    }
    pub async fn get(&self, endpoint: String) -> Result<Response, Error> {
        
        let full_url = format!("{}{}", self.base_url, endpoint);
        
        Ok(reqwest::get(&full_url).await?)
    }
}