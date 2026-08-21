## Requirements

- Docker: This project used `docker-compose` to run the services
- LLM: An OpenAI compatible endpoint for LLM inference. By default the project expects it to be running at `http://localhost:1234` 

## Run

```
docker-compose up -d --build
```

Then open [Frontend - http://localhost](http://localhost) and [Mail service - http://localhost:8025](http://localhost:8025)