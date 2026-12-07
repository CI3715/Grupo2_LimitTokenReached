import { PingResponse } from "@/types/ping"

interface ConnectionDetailsProps{
    response:PingResponse;
    serverState:string;
    serverMessage:string; 
    serverVersion:string;
    responseTime:string;
}

export function ConnectionDetails({
    response, 
    responseTime,
    serverMessage, 
    serverState, 
    serverVersion
}:ConnectionDetailsProps){
    return(
        <dl className="connection-details">
            <div>
                <dt>{serverState}</dt>
                <dd>{response.estado}</dd>
            </div>
            <div>
                <dt>{serverMessage}</dt>
                <dd>{response.mensaje}</dd>
            </div>
            <div>
                <dt>{serverVersion}</dt>
                <dd>{response.version}</dd>
            </div>
            <div>
                <dt>{responseTime}</dt>
                <dd>{response.latencia_ms} ms</dd>
            </div>
        </dl>
    )
}