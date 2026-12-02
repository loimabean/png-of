# png-of

a simple Discord bot with a single command that sends a single image

inspired by the wonderful [png of estrogen pill](https://discord.com/users/1414716764893347941) bot

```
Usage: png-of --discord-token <DISCORD_TOKEN> --command-name <COMMAND_NAME> --command-description <COMMAND_DESCRIPTION> --attachment-path <ATTACHMENT_PATH>

Options:
  -t, --discord-token <DISCORD_TOKEN>
          The Discord bot token from the developer portal
  -n, --command-name <COMMAND_NAME>
          The command to register
  -d, --command-description <COMMAND_DESCRIPTION>
          The description Discord will display for the command
  -a, --attachment-path <ATTACHMENT_PATH>
          The path of the attachment to be added to the response
  -h, --help
          Print help
  -V, --version
          Print version
```

every argument can be given as either a command line argument or as an environment variable. this makes it convenient to deploy as a container!
