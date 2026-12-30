section: Fixed
* Send function tools in the flat Responses shape from `srx-agent run --protocol openai-responses`. The request body used the nested Chat Completions shape, where the Responses API does not find the tool `name`.
